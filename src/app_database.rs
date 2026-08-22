
    use rusqlite::{Connection, Result,params,named_params};
    use std::borrow::Cow;
    use std::time::Duration;
    use std::u32;
    use lofty::tag::items::Timestamp;
    use walkdir::WalkDir;
    use std::path::{PathBuf,Path};
    use std::{io,ffi::OsStr,};
    use super::metadata_scraper::{ScrapeResult,check_path,tag_info,track_info};
    use crate::metadata_scraper;




    pub struct Track{
        pub track_id: u32,
        pub track_title: Option<String>,
        pub track_number: Option<u32>,
        pub duration: u64,
        pub file_path: String,
        pub album_id: Option<u32>,
    }

    pub struct Album{
        pub album_id: u32,
        pub album_title: Option<String>,
        pub album_year: Option<String>

    }
    pub struct Artist{
        pub artist_id: u32,
        artist_name: String
    }

    pub struct SongArtists {
        track_id:u32,
        artist_id: u32,
    }
    pub struct Tags {
            tag_id: u32,
            tag_name: String
    }
    pub struct TrackTagging{
        track_id: u32,
        tag_id: u32
    }
    // constants
    const DATABASE_FILENAME: &str = "Music_database.db";
    const INIT_SCRIPT: &str =  r#"
    PRAGMA foreign_keys = ON;


    CREATE TABLE IF NOT EXISTS Artist (
        artist_id INTEGER PRIMARY KEY ,
        artist_name TEXT NOT NULL UNIQUE
    );

    CREATE TABLE IF NOT EXISTS Album (
        album_id INTEGER PRIMARY KEY ,
        album_title TEXT NOT NULL,
        album_year TEXT, --use ISO8601
        artist_id INTEGER ,
        FOREIGN KEY (artist_id) REFERENCES Artist(artist_id) ON DELETE SET NULL,
        UNIQUE (album_title,artist_id)
    );
    CREATE TABLE IF NOT EXISTS Tracks (
        track_id INTEGER PRIMARY KEY ,
        track_title TEXT NOT NULL,
        track_number INTEGER,
        duration INTEGER NOT NULL,
        file_path TEXT NOT NULL UNIQUE,
        album_id INTEGER,
        track_date TEXT, -- Use ISO8601
        FOREIGN KEY (album_id) REFERENCES Album(album_id) ON DELETE SET NULL
    );


    CREATE TABLE IF NOT EXISTS Song_artists (
        track_id INTEGER NOT NULL,
        artist_id INTEGER NOT NULL,
        PRIMARY KEY (track_id, artist_id),
        FOREIGN KEY (track_id) REFERENCES Tracks(track_id) ON DELETE CASCADE,
        FOREIGN KEY (artist_id) REFERENCES Artist(artist_id) ON DELETE CASCADE
    );


    CREATE TABLE IF NOT EXISTS Tags (
        tag_id INTEGER PRIMARY KEY,
        tag_name TEXT NOT NULL UNIQUE
    );

    CREATE TABLE IF NOT EXISTS Track_tagging (
        track_id INTEGER NOT NULL,
        tag_id INTEGER NOT NULL,
        PRIMARY KEY (track_id, tag_id),
        FOREIGN KEY (track_id) REFERENCES Tracks(track_id) ON DELETE CASCADE,
        FOREIGN KEY (tag_id) REFERENCES Tags(tag_id) ON DELETE CASCADE
    );

    -- 1. Create the unified FTS5 virtual table
    CREATE VIRTUAL TABLE IF NOT EXISTS search_fts USING fts5(
        id UNINDEXED,         -- Primary key of the entity
        type UNINDEXED,       -- 'artist', 'album', 'track', 'tag'
        title,                -- Primary name (Track name, Album title, Artist name, Tag name)
        context,              -- Secondary keywords (Artists for tracks/albums, Album for tracks)
        tokenize = 'unicode61 remove_diacritics 2'
    );

    -- =========================================================
    -- ARTIST TRIGGERS
    -- =========================================================
    CREATE TRIGGER IF NOT EXISTS artist_ai AFTER INSERT ON Artist BEGIN
        INSERT INTO search_fts(id, type, title, context)
        VALUES (NEW.artist_id, 'artist', NEW.artist_name, '');
    END;

    CREATE TRIGGER IF NOT EXISTS artist_au AFTER UPDATE OF artist_name ON Artist BEGIN
        -- 1. Update the artist search record
        DELETE FROM search_fts WHERE id = OLD.artist_id AND type = 'artist';
        INSERT INTO search_fts(id, type, title, context)
        VALUES (NEW.artist_id, 'artist', NEW.artist_name, '');

        -- 2. Refresh search records for albums by this artist
        DELETE FROM search_fts
        WHERE id IN (SELECT album_id FROM Album WHERE artist_id = NEW.artist_id)
          AND type = 'album';

        INSERT INTO search_fts(id, type, title, context)
        SELECT album_id, 'album', album_title, NEW.artist_name
        FROM Album
        WHERE artist_id = NEW.artist_id;

        -- 3. Refresh search records for tracks associated with this artist
        DELETE FROM search_fts
        WHERE id IN (SELECT track_id FROM Song_artists WHERE artist_id = NEW.artist_id)
          AND type = 'track';

        INSERT INTO search_fts(id, type, title, context)
        SELECT
            t.track_id,
            'track',
            t.track_title,
            TRIM(
                (
                    SELECT COALESCE(GROUP_CONCAT(a.artist_name, ' '), '')
                    FROM Song_artists sa
                    JOIN Artist a ON sa.artist_id = a.artist_id
                    WHERE sa.track_id = t.track_id
                ) || ' ' || COALESCE((SELECT al.album_title FROM Album al WHERE al.album_id = t.album_id), '')
            )
        FROM Tracks t
        WHERE t.track_id IN (SELECT track_id FROM Song_artists WHERE artist_id = NEW.artist_id);
    END;

    CREATE TRIGGER IF NOT EXISTS artist_ad AFTER DELETE ON Artist BEGIN
        DELETE FROM search_fts WHERE id = OLD.artist_id AND type = 'artist';
    END;

    -- =========================================================
    -- ALBUM TRIGGERS
    -- =========================================================
    CREATE TRIGGER IF NOT EXISTS album_ai AFTER INSERT ON Album BEGIN
        INSERT INTO search_fts(id, type, title, context)
        VALUES (
            NEW.album_id,
            'album',
            NEW.album_title,
            COALESCE((SELECT artist_name FROM Artist WHERE artist_id = NEW.artist_id), '')
        );
    END;

    CREATE TRIGGER IF NOT EXISTS album_au AFTER UPDATE OF album_title, artist_id ON Album BEGIN
        -- 1. Update the album search record
        DELETE FROM search_fts WHERE id = OLD.album_id AND type = 'album';
        INSERT INTO search_fts(id, type, title, context)
        VALUES (
            NEW.album_id,
            'album',
            NEW.album_title,
            COALESCE((SELECT artist_name FROM Artist WHERE artist_id = NEW.artist_id), '')
        );

        -- 2. Refresh search records for tracks belonging to this album
        DELETE FROM search_fts
        WHERE id IN (SELECT track_id FROM Tracks WHERE album_id = NEW.album_id)
          AND type = 'track';

        INSERT INTO search_fts(id, type, title, context)
        SELECT
            t.track_id,
            'track',
            t.track_title,
            TRIM(
                (
                    SELECT COALESCE(GROUP_CONCAT(a.artist_name, ' '), '')
                    FROM Song_artists sa
                    JOIN Artist a ON sa.artist_id = a.artist_id
                    WHERE sa.track_id = t.track_id
                ) || ' ' || NEW.album_title
            )
        FROM Tracks t
        WHERE t.album_id = NEW.album_id;
    END;

    CREATE TRIGGER IF NOT EXISTS album_ad AFTER DELETE ON Album BEGIN
        DELETE FROM search_fts WHERE id = OLD.album_id AND type = 'album';
    END;

    -- =========================================================
    -- TRACKS & SONG_ARTISTS TRIGGERS
    -- =========================================================

    -- When a track is inserted
    CREATE TRIGGER IF NOT EXISTS tracks_ai AFTER INSERT ON Tracks BEGIN
        INSERT INTO search_fts(id, type, title, context)
        VALUES (
            NEW.track_id,
            'track',
            NEW.track_title,
            TRIM(
                (
                    SELECT COALESCE(GROUP_CONCAT(a.artist_name, ' '), '')
                    FROM Song_artists sa
                    JOIN Artist a ON sa.artist_id = a.artist_id
                    WHERE sa.track_id = NEW.track_id
                ) || ' ' || COALESCE((SELECT album_title FROM Album WHERE album_id = NEW.album_id), '')
            )
        );
    END;

    -- When a track is updated
    CREATE TRIGGER IF NOT EXISTS tracks_au AFTER UPDATE OF track_title, album_id ON Tracks BEGIN
        DELETE FROM search_fts WHERE id = OLD.track_id AND type = 'track';
        INSERT INTO search_fts(id, type, title, context)
        VALUES (
            NEW.track_id,
            'track',
            NEW.track_title,
            TRIM(
                (
                    SELECT COALESCE(GROUP_CONCAT(a.artist_name, ' '), '')
                    FROM Song_artists sa
                    JOIN Artist a ON sa.artist_id = a.artist_id
                    WHERE sa.track_id = NEW.track_id
                ) || ' ' || COALESCE((SELECT album_title FROM Album WHERE album_id = NEW.album_id), '')
            )
        );
    END;

    -- When a track is deleted
    CREATE TRIGGER IF NOT EXISTS tracks_ad AFTER DELETE ON Tracks BEGIN
        DELETE FROM search_fts WHERE id = OLD.track_id AND type = 'track';
    END;

    -- When artists are linked to a track
    CREATE TRIGGER IF NOT EXISTS song_artists_ai AFTER INSERT ON Song_artists BEGIN
        DELETE FROM search_fts WHERE id = NEW.track_id AND type = 'track';
        INSERT INTO search_fts(id, type, title, context)
        SELECT
            t.track_id,
            'track',
            t.track_title,
            TRIM(
                (
                    SELECT COALESCE(GROUP_CONCAT(a.artist_name, ' '), '')
                    FROM Song_artists sa
                    JOIN Artist a ON sa.artist_id = a.artist_id
                    WHERE sa.track_id = t.track_id
                ) || ' ' || COALESCE((SELECT al.album_title FROM Album al WHERE al.album_id = t.album_id), '')
            )
        FROM Tracks t
        WHERE t.track_id = NEW.track_id;
    END;

    -- When an artist association is modified
    CREATE TRIGGER IF NOT EXISTS song_artists_au AFTER UPDATE ON Song_artists BEGIN
        -- Refresh old track if track_id changed
        DELETE FROM search_fts WHERE id = OLD.track_id AND type = 'track';
        INSERT INTO search_fts(id, type, title, context)
        SELECT
            t.track_id,
            'track',
            t.track_title,
            TRIM(
                (
                    SELECT COALESCE(GROUP_CONCAT(a.artist_name, ' '), '')
                    FROM Song_artists sa
                    JOIN Artist a ON sa.artist_id = a.artist_id
                    WHERE sa.track_id = t.track_id
                ) || ' ' || COALESCE((SELECT al.album_title FROM Album al WHERE al.album_id = t.album_id), '')
            )
        FROM Tracks t
        WHERE t.track_id = OLD.track_id;

        -- Refresh new track
        DELETE FROM search_fts WHERE id = NEW.track_id AND type = 'track';
        INSERT INTO search_fts(id, type, title, context)
        SELECT
            t.track_id,
            'track',
            t.track_title,
            TRIM(
                (
                    SELECT COALESCE(GROUP_CONCAT(a.artist_name, ' '), '')
                    FROM Song_artists sa
                    JOIN Artist a ON sa.artist_id = a.artist_id
                    WHERE sa.track_id = t.track_id
                ) || ' ' || COALESCE((SELECT al.album_title FROM Album al WHERE al.album_id = t.album_id), '')
            )
        FROM Tracks t
        WHERE t.track_id = NEW.track_id;
    END;

    -- When an artist is unlinked from a track
    CREATE TRIGGER IF NOT EXISTS song_artists_ad AFTER DELETE ON Song_artists BEGIN
        DELETE FROM search_fts WHERE id = OLD.track_id AND type = 'track';
        INSERT INTO search_fts(id, type, title, context)
        SELECT
            t.track_id,
            'track',
            t.track_title,
            TRIM(
                (
                    SELECT COALESCE(GROUP_CONCAT(a.artist_name, ' '), '')
                    FROM Song_artists sa
                    JOIN Artist a ON sa.artist_id = a.artist_id
                    WHERE sa.track_id = t.track_id
                ) || ' ' || COALESCE((SELECT al.album_title FROM Album al WHERE al.album_id = t.album_id), '')
            )
        FROM Tracks t
        WHERE t.track_id = OLD.track_id;
    END;

    -- =========================================================
    -- TAG TRIGGERS
    -- =========================================================
    CREATE TRIGGER IF NOT EXISTS tags_ai AFTER INSERT ON Tags BEGIN
        INSERT INTO search_fts(id, type, title, context)
        VALUES (NEW.tag_id, 'tag', NEW.tag_name, '');
    END;

    CREATE TRIGGER IF NOT EXISTS tags_au AFTER UPDATE OF tag_name ON Tags BEGIN
        DELETE FROM search_fts WHERE id = OLD.tag_id AND type = 'tag';
        INSERT INTO search_fts(id, type, title, context)
        VALUES (NEW.tag_id, 'tag', NEW.tag_name, '');
    END;

    CREATE TRIGGER IF NOT EXISTS tags_ad AFTER DELETE ON Tags BEGIN
        DELETE FROM search_fts WHERE id = OLD.tag_id AND type = 'tag';
    END;

        "#;

    pub fn path(path: &str) -> Result<Connection> {
        let conn = Connection::open(path)?;
        Ok(conn)
    }
    pub fn initialize(conn: &Connection) -> Result<()> {
        conn.execute_batch(INIT_SCRIPT)?;
        println!("Successfully initialized the database");
        Ok(())
    }

    pub fn insert_artist(conn: &mut Connection, artist_names: &[String]) -> Result<()>  {
        let tx = conn.transaction()?;

        for artist in artist_names.iter() {
            tx.execute ("INSERT OR IGNORE INTO Artist(artist_name) values (?1)",
                params![artist],)?;
        }

        tx.commit()?;
        Ok(())
    }
    pub fn find_artist_ids(conn: &Connection, artist_names:&[String]) -> Result<Vec<u32>> {
        let mut result = Vec::new();
        for artist in artist_names.iter() {
            let artist_id: u32 =  conn.query_row_and_then("SELECT artist_id FROM Artist WHERE artist_name = ?1",
                [artist],
                |row| row.get(0),
            )?;

        result.push(artist_id);
        };
        Ok(result)
    }
     pub fn insert_track(conn: &Connection, track: ScrapeResult, album_id: Option<u32>) -> Result<()> {
        conn.execute (
            "INSERT OR IGNORE INTO
            Tracks(track_title,track_number,duration,file_path,album_id,track_date)
            VALUES (:track_title,:track_number,:duration,:file_path,:album_id,:track_date)",
            named_params! {
                    ":track_title": track.track_title,
                    ":track_number": track.track_number,
                    ":duration": track.duration,
                    ":file_path": track.file_path,
                    ":album_id": album_id,
                    ":track_date": track.track_year
                },
        )?;
        Ok(())
    }
    pub fn find_track_id(conn: & Connection,file_path: & str) -> Result<u32>{
        let track_id =  conn.query_row_and_then("SELECT track_id FROM Tracks WHERE file_path = ?1",
            params![file_path],
            |row| row.get(0),
        )?;
     Ok(track_id)
    }

    pub fn insert_album (conn: &Connection, album: & ScrapeResult,artist_id:  & Option<u32>) -> Result<()> {
        conn.execute(
            " INSERT OR IGNORE INTO Album(album_title, artist_id, album_year)
            VALUES (:album_title, :artist_id, :album_year)",
            named_params!{
                ":album_title": album.album_title.as_ref(),
                ":artist_id": artist_id,
                ":album_year": album.track_year,
            },
        )?;
        Ok(())
    }
    pub fn find_album_id (conn: &Connection, artist_id: & Option<u32>, album_title: & Option<String>) -> Result<u32> {
        let album_id =  conn.query_row_and_then("SELECT album_id FROM Album WHERE album_title = ?1 AND artist_id = ?2",
            params![album_title,artist_id],
            |row| row.get(0),
        )?;
     Ok(album_id)
    }

    pub fn insert_song_artists (conn: &mut Connection, artist_id: & [u32], track_id: &u32) -> Result<()> {
        let tx = conn.transaction()?;

        for ids in artist_id.iter() {
            tx.execute ("INSERT OR IGNORE INTO Song_artists(artist_id,track_id) VALUES (:artist_id,:track_id)",
                named_params!{
                    ":artist_id": ids,
                    ":track_id": track_id
                }
            )?;
        }

        tx.commit()?;
        Ok(())
    }
    pub fn insert_tags (conn: &Connection, tag_name: &str) -> Result<()> {
        conn.execute(" INSERT OR IGNORE INTO Tags(tag_name) VALUES (?1)",
            params![tag_name])?;
        Ok(())
    }
    pub fn find_tag_id (conn: &Connection, tag_name: &str) -> Result<u32> {
        let tag_id = conn.query_row_and_then("SELECT tag_id FROM Tags WHERE tag_name = ?1",
            params![tag_name],
            |row| row.get(0)
        )?;
        Ok(tag_id)
    }
    pub fn insert_taggings (conn: & Connection, track_id: & u32, tag_id: & u32) -> Result<()> {
        conn.execute("INSERT OR IGNORE INTO Track_tagging(track_id,tag_id) VALUES (:track_id, :tag_id)",
        named_params!{
            ":track_id": track_id,
            ":tag_id": tag_id,
        })?;
        Ok(())
    }

    pub fn new_track( mut conn: & mut Connection, path_str:  & str) {
        let checked_path= match metadata_scraper::check_path(path_str) {
            Ok(path) => path,
            Err(error) => panic!("Problem opening the file: {error:?}")
        };

        let result = metadata_scraper::track_info(&checked_path,path_str);

        insert_artist(&mut conn,&result.artist_names).expect("failed to insert artist");

        let artist_ids = find_artist_ids(&conn,&result.artist_names).expect("Couldn't find artist_ids");
        insert_album(& conn, & result, & artist_ids.first().copied()).expect("Couldn't insert album");
        let album_id = find_album_id(& conn,  & artist_ids.first().copied(), & result.album_title).ok();
        insert_track(& conn, result,album_id).expect("Couldn't insert track");
        let track_id = find_track_id(&conn, & path_str).expect("Couldn't find track id");
        insert_song_artists(&mut conn, & artist_ids, & track_id).expect("Couldn't insert song artists");

    }

    pub fn find_files(path_location: impl AsRef<Path>) -> io::Result<Vec<PathBuf>> {

        let root = path_location.as_ref();
        // Ensure root directory exists and is a directory
        if !root.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("Directory not found or is not a directory: {}", root.display()),
            ));
        }

        let allowed_extensions = [
            // Standard MPEG / AAC
            "mp3", "mp2", "mp1", "aac", "m4a", "m4b", "m4p", "m4v", "mp4",

            // Ogg containers & Xiph formats
            "ogg", "oga", "opus", "flac", "spx",

            // Uncompressed & PCM / RIFF
            "wav", "wave", "aif", "aiff", "aifc",

            // Other lossless & specialized audio formats
            "ape", "wv", "mpc",

            // Module & Tracker music
            "it", "s3m", "xm", "mod"
        ];
        let mut music_filepaths: Vec<PathBuf> = Vec::new();
   for entry in WalkDir::new(path_location).into_iter().flatten() {

       if !entry.file_type().is_file() {
           continue;
       }

       let path = entry.path();

       let is_music = path.extension().and_then(OsStr::to_str).is_some_and(|ext| allowed_extensions.contains(&ext.to_ascii_lowercase().as_str()));

        if is_music {
            music_filepaths.push(path.to_path_buf());
        }
       }
       for path in &music_filepaths {
           println!("{}",path.display());
       }
       Ok(music_filepaths)
    }

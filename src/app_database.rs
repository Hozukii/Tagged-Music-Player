
    use rusqlite::{Connection, Result,params,named_params};
    use std::borrow::Cow;
    use std::time::Duration;
use std::u32;
    use lofty::tag::items::Timestamp;
    use super::metadata_scraper::ScrapeResult;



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

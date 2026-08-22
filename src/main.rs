use lofty::prelude::*;
use lofty::probe::Probe;

use std::path::Path;
use Player::app_database;
use Player::metadata_scraper;
use Player::metadata_scraper::ScrapeResult;
use Player::search_engine;
use Player::search_engine::{SearchHit};
use std::io::{self, Write};

fn main() {
    let mut db_path =
        app_database::path("Music_database.db").expect("Was not able to open/create database file");
    app_database::initialize(&db_path).expect("Was not able to create database");

    // /home/hozu/Downloads/Music/Tiffany Day - HALO (2026)/Tiffany Day/HALO (2026)/06 - NO LUCK.flac
    // /home/hozu/Downloads/Music/Erica I don't know nightcore.mp3
    // /home/hozu/Downloads/Music/Hikaru Utada - First Love (1999)/Hikaru Utada/First Love (1999)/05 - 甘いワナ ～Paint It, Black.mp3
    // /home/hozu/Downloads/Music/Tiffany Day - HALO (2026)/Tiffany Day/HALO (2026)/03 - SAME LA.flac


    for track_filepaths in app_database::find_files("/home/hozu/Downloads/Music/").expect("Couldn't return PathBuf vector") {
        app_database::new_track(& mut db_path, track_filepaths.to_str().expect("Couldn't unwrap track_filepaths"));
    }
    loop {
        println!("Search for:");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        io::stdin().read_line(&mut input).expect("Failed to read input");

        // Remove ONLY the newline character (\n or \r\n), preserving spaces
        let result = input.trim_end_matches(['\r', '\n']);

        let search_result = search_engine::search_all(&db_path,& result).expect("Couldn't search");
        for search_iter in search_result {
            println!("name:{}     type: {}     id: {}",search_iter.title,search_iter.entity_type,search_iter.id);
        }
    }

    /*
    let path_str = "/home/hozu/Downloads/Music/Tiffany Day - HALO (2026)/Tiffany Day/HALO (2026)/06 - NO LUCK.flac";
    let checked_path= match metadata_scraper::check_path(path_str) {
        Ok(path) => path,
        Err(error) => panic!("Problem opening the file: {error:?}")
    };


    let result = metadata_scraper::track_info(&checked_path,path_str);
    app_database::insert_artist(&mut db_path,&result.artist_names).expect("failed to insert artist");
    let artist_ids = app_database::find_artist_ids(&db_path,&result.artist_names).expect("Couldn't find artist_ids");
    app_database::insert_album(& db_path, & result, & artist_ids.first().copied()).expect("Couldn't insert album");
    let album_id = app_database::find_album_id(& db_path,  & artist_ids.first().copied(), & result.album_title).ok();
    app_database::insert_track(& db_path, result,album_id).expect("Couldn't insert track");
    let track_id = app_database::find_track_id(&db_path, & path_str).expect("Couldn't find track id");
    app_database::insert_song_artists(&mut db_path, & artist_ids, & track_id).expect("Couldn't insert song artists");



    app_database::insert_tags(& db_path, "Asian").expect("Couldn't insert tag");
    let tag_id = app_database::find_tag_id(& db_path, "Asian").expect("Couldn't find tag");
    let track_id = app_database::find_track_id(&db_path, & path_str).expect("Couldn't find track_id to add the tag");
    app_database::insert_taggings(& db_path, &track_id, &tag_id).expect("Couldn't insert taggings")

    // app_database::insert_song_artists(& mut db_path, artist_ids.expect("Couldn't find artists to insert"), track_id);

    */
}

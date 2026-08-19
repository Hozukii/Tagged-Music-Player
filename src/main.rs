use lofty::prelude::*;
use lofty::probe::Probe;

use std::path::Path;
use Player::app_database;
use Player::metadata_scraper;
use Player::metadata_scraper::ScrapeResult;


fn main() {
    let mut db_path =
        app_database::path("Music_database.db").expect("Was not able to open/create database file");
    app_database::initialize(&db_path).expect("Was not able to create database");

    // /home/hozu/Downloads/Music/Tiffany Day - HALO (2026)/Tiffany Day/HALO (2026)/06 - NO LUCK.flac
    // /home/hozu/Downloads/Music/Erica I don't know nightcore.mp3
    // /home/hozu/Downloads/Music/Hikaru Utada - First Love (1999)/Hikaru Utada/First Love (1999)/05 - 甘いワナ ～Paint It, Black.mp3
    // /home/hozu/Downloads/Music/Tiffany Day - HALO (2026)/Tiffany Day/HALO (2026)/03 - SAME LA.flac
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
    app_database::insert_taggings(& db_path, &track_id, &tag_id).expect("Couldn't insert taggings")
    //    pub fn find_track_id(conn: & Connection,file_path: & str) -> Result<u32>{

    // app_database::insert_song_artists(& mut db_path, artist_ids.expect("Couldn't find artists to insert"), track_id);

    // pub fn check_path(path_str: &str) -> Result<TaggedFile,FileParseError>
    // pub fn track_info<'a>(tagged_file: &'a TaggedFile, file_path: & str,album_id: Option<u32>) -> NewTrack{
    // pub fn tag_info(tagged_file: TaggedFile) {
    // pub fn insert_artist(conn: Connection, artist_name: Option<Cow<'_, str>>) -> Result<()>  {
    // pub fn insert_track(conn: Connection, track_title: Option<Cow<'_, str>> , track_number: Option<u32>, file_path: &str, duration: Duration, album_id: Option<u32>, track_date: Option<Timestamp>) -> Result<()> {
    // pub fn insert_album (conn:Connection,album: NewAlbum) -> Result<()> {

    // check path
    // show info
    // pass into artist
    // pass into album
    // pass into track
    //
}

use lofty::error::FileParseError;
use lofty::prelude::*;
use lofty::probe::Probe;
use lofty::file::{TaggedFile,TaggedFileExt};
use lofty::tag::Tag;
use std::path::Path;
#[derive(Debug)]
pub struct ScrapeResult {
    pub track_title: Option<String>,
    pub track_number: Option<u32>,
    pub duration: u32,
    pub file_path: String,
    pub album_title: Option<String>,
    pub track_year: Option<String>,
    pub artist_names: Vec<String>


}

pub fn check_path(path_str: &str) -> Result<TaggedFile,FileParseError> {
    let path = Path::new(path_str);
    Probe::open(path).unwrap().read()
}
pub fn track_info(tagged_file: &TaggedFile, file_path: & str,) -> ScrapeResult{
    let tag = match tagged_file.primary_tag() {
        Some(primary_tag) => primary_tag,
        // If the "primary" tag doesn't exist, we just grab the
        // first tag we can find. Realistically, a tag reader would likely
        // iterate through the tags to find a suitable one.
        None => tagged_file.first_tag().expect("ERROR: No tags found!"),
    };
    let properties = tagged_file.properties();
    let duration = properties.duration().as_secs();

    let result = ScrapeResult {
        track_title: tag.title().map(|t| t.into_owned()),
        track_number: tag.track(),
        duration: duration as u32,
        file_path: file_path.to_string(),
        album_title: tag.album().map(|t| t.into_owned()),
        track_year:  tag.date().map(|ts| ts.to_string()),
        artist_names: tag
            .get_strings(ItemKey::TrackArtist)
            .map(str::to_owned)        // or String::from
            .collect()
    };
    println!("{:#?}", result);
    result
}


pub fn tag_info(tagged_file: TaggedFile) {
let tag = match tagged_file.primary_tag() {
    Some(primary_tag) => primary_tag,
    // If the "primary" tag doesn't exist, we just grab the
    // first tag we can find. Realistically, a tag reader would likely
    // iterate through the tags to find a suitable one.
    None => tagged_file.first_tag().expect("ERROR: No tags found!"),
    };
    println!("--- Tag Information ---");
    println!("track_title: {}", tag.title().as_deref().unwrap_or("None"));
    println!("artist_title: {}", tag.artist().as_deref().unwrap_or("None"));
    println!("album_title: {}", tag.album().as_deref().unwrap_or("None"));
    println!("track_number: {}", tag.track().unwrap_or(0));
    let date = tag.date().unwrap_or("0000".parse().unwrap());
    println!("date: {date}");
    println!("year:{}, month:{}, day:{}",date.year,date.month.unwrap_or(0),date.day.unwrap_or(0));


    let properties = tagged_file.properties();
    let duration = properties.duration().as_secs();
    let duration_minutes = duration / 60;
    let duration_seconds = duration % 60;
    println!(
        "duration: {}min {} secs ({} secs)",
        duration_minutes, duration_seconds, duration
    );


}

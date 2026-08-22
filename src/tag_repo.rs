    use rusqlite::{Connection, Result,params,named_params};
    use std::borrow::Cow;
    use std::time::Duration;
    use std::u32;
    use lofty::tag::items::Timestamp;
    use super::app_database::Track;


    pub struct SongFilter{
        pub search_term: Option<String>,
        pub artist_name: Option<String>,
        pub album_name: Option<String>,
        pub required_tags: Vec<String>, //AND
        pub any_of_tags: Vec<String>,  // OR
        pub exclude_tags: Vec<String>, // NOT
        pub limit:Option<usize>,
        pub offset: Option<usize>
    }


    impl SongFilter{
        pub fn new() -> Self {
            Self::Default()
        }
        pub fn with_artist(mut self, search_term: impl into<String>) -> Self{
            self.seach_term = Some(search_term.into());
            self
        }
        pub fn with_artist(mut self, artist_name: impl into<String>) -> Self{
            self.artist_name = Some(artist_name.into());
            self
        }
        pub fn with_album(mut self, album_nam: impl into<String>) -> Self{
            self.album_name = Some(album_name.into());
            self
        }
        pub fn with_required_tag(mut self, required_tags: impl into<String>) -> Self{
            self.required_tags.push(required_tags.into());
            self
        }
        pub fn any_of_tags(mut self, any_of_tags: impl into<String>) -> Self{
            self.any_of_tags.push(any_of_tags.into());
            self
        }
        pub fn any_of_tags(mut self, exclude_tags: impl into<String>) -> Self{
            self.exclude_tags.push(exclude_tags.into());
            self
        }
    }

pub fn Search_track(conn: &mut Connection, ) -> Result<Vec<Track>> {

}

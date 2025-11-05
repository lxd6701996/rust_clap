use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct ZhuanJi {
    #[serde(rename(serialize = "album_id", deserialize = "albumId"))]
    pub album_id: u16,
    #[serde(rename(serialize = "id", deserialize = "id"))]
    pub id: u16,
    #[serde(rename(serialize = "title", deserialize = "title"))]
    pub title: String,
    #[serde(rename(serialize = "url", deserialize = "url"))]
    pub url: String,
    #[serde(rename(serialize = "thumbnail_url", deserialize = "thumbnailUrl"))]
    pub thumbnail_url: String,
}

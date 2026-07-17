use serde::{
    Deserialize,
    Serialize,
};

#[derive(
    Debug,
    Serialize,
    Deserialize,
)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Bomb {
    #[serde(default)]
    pub(crate) id: String,

    #[serde(default)]
    pub(crate) artist: String,

    #[serde(default)]
    pub(crate) title: String,

    #[serde(default)]
    pub(crate) year: String,

    #[serde(default)]
    pub(crate) cover: String,

    #[serde(default)]
    pub(crate) spotify: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublishResult {
    pub(crate) message: String,
    pub(crate) commit_created: bool,
    pub(crate) branch: String,
}

#[derive(
    Debug,
    Default,
    Serialize,
)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImportedTrackLinks {
    pub(crate) spotify: String,
    pub(crate) deezer: String,
    pub(crate) apple_music: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ImportedTrack {
    pub(crate) original_url: String,
    pub(crate) platform: String,
    pub(crate) artist: String,
    pub(crate) title: String,
    pub(crate) year: String,
    pub(crate) cover_url: String,
    pub(crate) preview_url: String,
    pub(crate) links: ImportedTrackLinks,
}

#[derive(Debug, Deserialize)]
pub(crate) struct SpotifyOEmbedResponse {
    #[serde(default)]
    pub(crate) title: String,

    #[serde(default)]
    pub(crate) author_name: String,

    #[serde(default)]
    pub(crate) thumbnail_url: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DeezerArtist {
    #[serde(default)]
    pub(crate) name: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DeezerAlbum {
    #[serde(default)]
    pub(crate) cover_xl: String,

    #[serde(default)]
    pub(crate) cover_big: String,

    #[serde(default)]
    pub(crate) release_date: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DeezerApiError {
    #[serde(default)]
    pub(crate) message: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DeezerTrackResponse {
    pub(crate) title: Option<String>,
    pub(crate) artist: Option<DeezerArtist>,
    pub(crate) album: Option<DeezerAlbum>,
    pub(crate) release_date: Option<String>,
    pub(crate) preview: Option<String>,
    pub(crate) link: Option<String>,
    pub(crate) error: Option<DeezerApiError>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ItunesResponse {
    #[serde(default)]
    pub(crate) results: Vec<ItunesTrack>,
}

#[derive(
    Debug,
    Clone,
    Deserialize,
)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ItunesTrack {
    pub(crate) track_name: Option<String>,
    pub(crate) artist_name: Option<String>,
    pub(crate) release_date: Option<String>,
    pub(crate) artwork_url_100: Option<String>,
    pub(crate) preview_url: Option<String>,
    pub(crate) track_view_url: Option<String>,
    pub(crate) wrapper_type: Option<String>,
    pub(crate) kind: Option<String>,
}
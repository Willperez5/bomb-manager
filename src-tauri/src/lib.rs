use serde::{
    de::DeserializeOwned,
    Deserialize,
    Serialize,
};

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::Duration;

use reqwest::header::CONTENT_TYPE;
use url::Url;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Bomb {
    #[serde(default)]
    id: String,

    #[serde(default)]
    artist: String,

    #[serde(default)]
    title: String,

    #[serde(default)]
    year: String,

    #[serde(default)]
    cover: String,

    #[serde(default)]
    spotify: String,

    #[serde(default)]
    deezer: String,

    #[serde(default)]
    apple_music: String,

    #[serde(default)]
    preview_url: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PublishResult {
    message: String,
    commit_created: bool,
    branch: String,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct ImportedTrackLinks {
    spotify: String,
    deezer: String,
    apple_music: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ImportedTrack {
    original_url: String,
    platform: String,
    artist: String,
    title: String,
    year: String,
    cover_url: String,
    preview_url: String,
    links: ImportedTrackLinks,
}

#[derive(Debug, Deserialize)]
struct SpotifyOEmbedResponse {
    #[serde(default)]
    title: String,

    #[serde(default)]
    author_name: String,

    #[serde(default)]
    thumbnail_url: String,
}

#[derive(Debug, Deserialize)]
struct DeezerArtist {
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct DeezerAlbum {
    #[serde(default)]
    cover_xl: String,

    #[serde(default)]
    cover_big: String,

    #[serde(default)]
    release_date: String,
}

#[derive(Debug, Deserialize)]
struct DeezerApiError {
    #[serde(default)]
    message: String,
}

#[derive(Debug, Deserialize)]
struct DeezerTrackResponse {
    title: Option<String>,
    artist: Option<DeezerArtist>,
    album: Option<DeezerAlbum>,
    release_date: Option<String>,
    preview: Option<String>,
    link: Option<String>,
    error: Option<DeezerApiError>,
}

#[derive(Debug, Deserialize)]
struct ItunesResponse {
    #[serde(default)]
    results: Vec<ItunesTrack>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ItunesTrack {
    track_name: Option<String>,
    artist_name: Option<String>,
    release_date: Option<String>,
    artwork_url_100: Option<String>,
    preview_url: Option<String>,
    track_view_url: Option<String>,
    wrapper_type: Option<String>,
    kind: Option<String>,
}

fn get_bombs_path(project_path: &str) -> PathBuf {
    PathBuf::from(project_path)
        .join("data")
        .join("bombs.json")
}

fn git_program() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "/usr/bin/git"
    }

    #[cfg(not(target_os = "macos"))]
    {
        "git"
    }
}

fn run_git(
    project_path: &Path,
    arguments: &[&str],
) -> Result<String, String> {
    let output = Command::new(git_program())
        .args(arguments)
        .current_dir(project_path)
        .output()
        .map_err(|error| {
            format!(
                "Impossible de lancer Git : {error}"
            )
        })?;

    let stdout =
        String::from_utf8_lossy(&output.stdout)
            .trim()
            .to_string();

    let stderr =
        String::from_utf8_lossy(&output.stderr)
            .trim()
            .to_string();

    if output.status.success() {
        if !stdout.is_empty() {
            Ok(stdout)
        } else {
            Ok(stderr)
        }
    } else {
        let details = if !stderr.is_empty() {
            stderr
        } else if !stdout.is_empty() {
            stdout
        } else {
            "Git a renvoyé une erreur inconnue."
                .to_string()
        };

        Err(details)
    }
}

fn create_http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent(
            "Bomb Manager/0.1 FishBomb desktop application",
        )
        .build()
        .map_err(|error| {
            format!(
                "Impossible de préparer la connexion internet : {error}"
            )
        })
}

async fn get_json<T>(
    client: &reqwest::Client,
    request: reqwest::RequestBuilder,
    service_name: &str,
) -> Result<T, String>
where
    T: DeserializeOwned,
{
    let response = request
        .send()
        .await
        .map_err(|error| {
            format!(
                "Impossible de contacter {service_name} : {error}"
            )
        })?;

    let status = response.status();

    if !status.is_success() {
        return Err(format!(
            "{service_name} a renvoyé l’erreur HTTP {status}."
        ));
    }

    response.json::<T>().await.map_err(|error| {
        format!(
            "La réponse de {service_name} est invalide : {error}"
        )
    })
}

fn detect_platform_from_url(
    original_url: &str,
) -> Result<String, String> {
    let parsed_url =
        Url::parse(original_url).map_err(|_| {
            "Le lien fourni n’est pas une URL valide."
                .to_string()
        })?;

    let hostname = parsed_url
        .host_str()
        .unwrap_or_default()
        .trim_start_matches("www.")
        .to_lowercase();

    if hostname == "open.spotify.com"
        || hostname.ends_with(".spotify.com")
        || hostname == "spotify.link"
    {
        return Ok("spotify".to_string());
    }

    if hostname == "deezer.com"
        || hostname.ends_with(".deezer.com")
        || hostname == "deezer.page.link"
    {
        return Ok("deezer".to_string());
    }

    if hostname == "music.apple.com"
        || hostname.ends_with(".music.apple.com")
        || hostname == "apple.co"
    {
        return Ok("appleMusic".to_string());
    }

    Err(
        "Ce lien n’appartient pas à Spotify, Deezer ou Apple Music."
            .to_string(),
    )
}

fn extract_year(date: &str) -> String {
    date.chars().take(4).collect()
}

fn high_resolution_artwork(
    artwork_url: &str,
) -> String {
    artwork_url
        .replace(
            "100x100bb",
            "2000x2000bb",
        )
        .replace(
            "100x100-75",
            "2000x2000-75",
        )
        .replace(
            "100x100",
            "2000x2000",
        )
}

fn high_resolution_spotify_artwork(
    artwork_url: &str,
) -> String {
    artwork_url
        .replace(
            "ab67616d00004851",
            "ab67616d0000b273",
        )
        .replace(
            "ab67616d00001e02",
            "ab67616d0000b273",
        )
        .replace(
            "ab67616d0000b273",
            "ab67616d0000b273",
        )
}

fn normalize_for_comparison(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .filter(|character| {
            character.is_alphanumeric()
                || character.is_whitespace()
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalize_for_matching(value: &str) -> String {
    normalize_for_comparison(value)
}

fn matching_score(
    result: &ItunesTrack,
    artist: &str,
    title: &str,
) -> i32 {
    let expected_artist =
        normalize_for_comparison(artist);

    let expected_title =
        normalize_for_comparison(title);

    let result_artist =
        normalize_for_comparison(
            result
                .artist_name
                .as_deref()
                .unwrap_or_default(),
        );

    let result_title =
        normalize_for_comparison(
            result
                .track_name
                .as_deref()
                .unwrap_or_default(),
        );

    let mut score = 0;

    if !expected_artist.is_empty()
        && result_artist == expected_artist
    {
        score += 8;
    } else if !expected_artist.is_empty()
        && (
            result_artist.contains(&expected_artist)
                || expected_artist
                    .contains(&result_artist)
        )
    {
        score += 4;
    }

    if !expected_title.is_empty()
        && result_title == expected_title
    {
        score += 10;
    } else if !expected_title.is_empty()
        && (
            result_title.contains(&expected_title)
                || expected_title
                    .contains(&result_title)
        )
    {
        score += 5;
    }

    if result.kind.as_deref() == Some("song") {
        score += 2;
    }

    score
}

fn choose_best_itunes_result(
    results: Vec<ItunesTrack>,
    artist: &str,
    title: &str,
) -> Option<ItunesTrack> {
    results
        .into_iter()
        .filter(|result| {
            result.track_name.is_some()
                && result.artist_name.is_some()
        })
        .max_by_key(|result| {
            matching_score(
                result,
                artist,
                title,
            )
        })
}

async fn search_itunes_track(
    client: &reqwest::Client,
    artist: &str,
    title: &str,
) -> Result<Option<ItunesTrack>, String> {
    let search_term =
        format!("{artist} {title}");

    let response: ItunesResponse = get_json(
        client,
        client
            .get("https://itunes.apple.com/search")
            .query(&[
                ("term", search_term.as_str()),
                ("country", "FR"),
                ("media", "music"),
                ("entity", "song"),
                ("limit", "15"),
            ]),
        "le catalogue Apple",
    )
    .await?;

    Ok(choose_best_itunes_result(
        response.results,
        artist,
        title,
    ))
}

fn enrich_with_itunes(
    imported_track: &mut ImportedTrack,
    apple_track: ItunesTrack,
) {
    if imported_track.artist.is_empty() {
        imported_track.artist =
            apple_track.artist_name.unwrap_or_default();
    }

    if imported_track.title.is_empty() {
        imported_track.title =
            apple_track.track_name.unwrap_or_default();
    }

    if imported_track.year.is_empty() {
        imported_track.year = apple_track
            .release_date
            .as_deref()
            .map(extract_year)
            .unwrap_or_default();
    }

    if imported_track.cover_url.is_empty() {
        imported_track.cover_url = apple_track
            .artwork_url_100
            .as_deref()
            .map(high_resolution_artwork)
            .unwrap_or_default();
    }

    if imported_track.preview_url.is_empty() {
        imported_track.preview_url =
            apple_track.preview_url.unwrap_or_default();
    }

    if imported_track.links.apple_music.is_empty() {
        imported_track.links.apple_music =
            apple_track.track_view_url.unwrap_or_default();
    }
}

async fn resolve_redirected_url(
    client: &reqwest::Client,
    original_url: &str,
    service_name: &str,
) -> Result<String, String> {
    let response = client
        .get(original_url)
        .send()
        .await
        .map_err(|error| {
            format!(
                "Impossible d’ouvrir le lien court {service_name} : {error}"
            )
        })?;

    let status = response.status();

    if !status.is_success() {
        return Err(format!(
            "Le lien court {service_name} a renvoyé l’erreur HTTP {status}."
        ));
    }

    let resolved_url =
        response.url().to_string();

    if resolved_url.trim().is_empty() {
        return Err(format!(
            "Impossible de déterminer l’adresse finale du lien {service_name}."
        ));
    }

    Ok(resolved_url)
}

fn url_hostname(original_url: &str) -> String {
    Url::parse(original_url)
        .ok()
        .and_then(|url| {
            url.host_str().map(str::to_string)
        })
        .unwrap_or_default()
        .trim_start_matches("www.")
        .to_lowercase()
}


fn songlink_platform_url(
    response: &serde_json::Value,
    platform_name: &str,
) -> String {
    response
        .get("linksByPlatform")
        .and_then(|platforms| {
            platforms.get(platform_name)
        })
        .and_then(|platform| {
            platform.get("url")
        })
        .and_then(|url| url.as_str())
        .unwrap_or_default()
        .trim()
        .to_string()
}

fn preferred_songlink_lookup_url(
    imported_track: &ImportedTrack,
) -> &str {
    if !imported_track.links.spotify.trim().is_empty() {
        return imported_track.links.spotify.trim();
    }

    if !imported_track.links.deezer.trim().is_empty() {
        return imported_track.links.deezer.trim();
    }

    if !imported_track
        .links
        .apple_music
        .trim()
        .is_empty()
    {
        return imported_track.links.apple_music.trim();
    }

    imported_track.original_url.trim()
}

async fn enrich_links_with_songlink(
    client: &reqwest::Client,
    imported_track: &mut ImportedTrack,
) {
    let lookup_url =
        preferred_songlink_lookup_url(imported_track)
            .to_string();

    if lookup_url.is_empty() {
        return;
    }

    let response = match client
        .get(
            "https://api.song.link/v1-alpha.1/links",
        )
        .query(&[
            ("url", lookup_url.as_str()),
            ("userCountry", "FR"),
        ])
        .send()
        .await
    {
        Ok(response) => response,
        Err(_) => return,
    };

    if !response.status().is_success() {
        return;
    }

    let songlink_data =
        match response.json::<serde_json::Value>().await {
            Ok(songlink_data) => songlink_data,
            Err(_) => return,
        };

    let spotify_url =
        songlink_platform_url(
            &songlink_data,
            "spotify",
        );

    let deezer_url =
        songlink_platform_url(
            &songlink_data,
            "deezer",
        );

    let apple_music_url =
        songlink_platform_url(
            &songlink_data,
            "appleMusic",
        );

    if !spotify_url.is_empty() {
        imported_track.links.spotify = spotify_url;
    }

    if !deezer_url.is_empty() {
        imported_track.links.deezer = deezer_url;
    }

    if !apple_music_url.is_empty() {
        imported_track.links.apple_music =
            apple_music_url;
    }
}

async fn import_spotify_track(
    client: &reqwest::Client,
    original_url: &str,
) -> Result<ImportedTrack, String> {
    let hostname =
        url_hostname(original_url);

    let metadata_url =
        if hostname == "spotify.link" {
            resolve_redirected_url(
                client,
                original_url,
                "Spotify",
            )
            .await?
        } else {
            original_url.to_string()
        };

    let spotify_data: SpotifyOEmbedResponse =
        get_json(
            client,
            client
                .get(
                    "https://open.spotify.com/oembed",
                )
                .query(&[
                    (
                        "url",
                        metadata_url.as_str(),
                    ),
                ]),
            "Spotify",
        )
        .await?;

    if spotify_data.title.trim().is_empty() {
        return Err(
            "Spotify n’a pas renvoyé le titre du morceau."
                .to_string(),
        );
    }

    let mut imported_track = ImportedTrack {
        original_url: original_url.to_string(),
        platform: "spotify".to_string(),
        artist: spotify_data.author_name,
        title: spotify_data.title,
        year: String::new(),
        cover_url:
            high_resolution_spotify_artwork(
                &spotify_data.thumbnail_url,
            ),
        preview_url: String::new(),

        links: ImportedTrackLinks {
            spotify: metadata_url.clone(),
            ..ImportedTrackLinks::default()
        },
    };

    if let Some(apple_track) =
        search_itunes_track(
            client,
            &imported_track.artist,
            &imported_track.title,
        )
        .await?
    {
        enrich_with_itunes(
            &mut imported_track,
            apple_track,
        );
    }

    Ok(imported_track)
}

fn extract_deezer_track_id(
    original_url: &str,
) -> Result<String, String> {
    let parsed_url =
        Url::parse(original_url).map_err(|_| {
            "Le lien Deezer est invalide."
                .to_string()
        })?;

    let path_segments = parsed_url
        .path_segments()
        .map(|segments| {
            segments.collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let track_position = path_segments
        .iter()
        .position(|segment| {
            *segment == "track"
        });

    let track_id = track_position
        .and_then(|position| {
            path_segments.get(position + 1)
        })
        .copied()
        .unwrap_or_default();

    if track_id.is_empty() {
        return Err(
            "Impossible de trouver l’identifiant du morceau Deezer dans ce lien."
                .to_string(),
        );
    }

    Ok(track_id.to_string())
}

async fn import_deezer_track(
    client: &reqwest::Client,
    original_url: &str,
) -> Result<ImportedTrack, String> {
    let resolved_url =
        match extract_deezer_track_id(
            original_url,
        ) {
            Ok(_) => original_url.to_string(),

            Err(_) => {
                resolve_redirected_url(
                    client,
                    original_url,
                    "Deezer",
                )
                .await?
            }
        };

    let track_id =
        extract_deezer_track_id(
            &resolved_url,
        )?;

    let endpoint =
        format!(
            "https://api.deezer.com/track/{track_id}"
        );

    let deezer_data: DeezerTrackResponse =
        get_json(
            client,
            client.get(endpoint),
            "Deezer",
        )
        .await?;

    if let Some(api_error) = deezer_data.error {
        return Err(format!(
            "Deezer n’a pas pu lire ce morceau : {}",
            api_error.message
        ));
    }

    let artist = deezer_data
        .artist
        .map(|artist| artist.name)
        .unwrap_or_default();

    let title =
        deezer_data.title.unwrap_or_default();

    if artist.is_empty() || title.is_empty() {
        return Err(
            "Deezer n’a pas renvoyé suffisamment d’informations pour ce morceau."
                .to_string(),
        );
    }

    let album = deezer_data.album;

    let cover_url = album
        .as_ref()
        .map(|album| {
            if !album.cover_xl.is_empty() {
                album.cover_xl.clone()
            } else {
                album.cover_big.clone()
            }
        })
        .unwrap_or_default();

    let album_release_date = album
        .as_ref()
        .map(|album| {
            album.release_date.clone()
        })
        .unwrap_or_default();

    let release_date = deezer_data
        .release_date
        .filter(|date| !date.is_empty())
        .unwrap_or(album_release_date);

    let deezer_link = deezer_data
        .link
        .filter(|link| !link.is_empty())
        .unwrap_or_else(|| {
            original_url.to_string()
        });

    let mut imported_track = ImportedTrack {
        original_url: original_url.to_string(),
        platform: "deezer".to_string(),
        artist,
        title,
        year: extract_year(&release_date),
        cover_url,
        preview_url:
            deezer_data.preview.unwrap_or_default(),

        links: ImportedTrackLinks {
            deezer: deezer_link,
            ..ImportedTrackLinks::default()
        },
    };

    if let Some(apple_track) =
        search_itunes_track(
            client,
            &imported_track.artist,
            &imported_track.title,
        )
        .await?
    {
        enrich_with_itunes(
            &mut imported_track,
            apple_track,
        );
    }

    Ok(imported_track)
}

fn extract_apple_track_id(
    original_url: &str,
) -> Result<String, String> {
    let parsed_url =
        Url::parse(original_url).map_err(|_| {
            "Le lien Apple Music est invalide."
                .to_string()
        })?;

    if let Some((_, track_id)) =
        parsed_url
            .query_pairs()
            .find(|(key, _)| key == "i")
    {
        if !track_id.is_empty() {
            return Ok(track_id.to_string());
        }
    }

    let last_segment = parsed_url
        .path_segments()
        .and_then(|segments| {
            segments
                .filter(|segment| !segment.is_empty())
                .last()
        })
        .unwrap_or_default();

    let numeric_id = last_segment
        .trim_start_matches("id");

    if !numeric_id.is_empty()
        && numeric_id
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return Ok(numeric_id.to_string());
    }

    Err(
        "Impossible de trouver l’identifiant du morceau Apple Music dans ce lien."
            .to_string(),
    )
}

async fn import_apple_track(
    client: &reqwest::Client,
    original_url: &str,
) -> Result<ImportedTrack, String> {
    let hostname =
        url_hostname(original_url);

    let metadata_url =
        if hostname == "apple.co" {
            resolve_redirected_url(
                client,
                original_url,
                "Apple Music",
            )
            .await?
        } else {
            original_url.to_string()
        };

    let track_id =
        extract_apple_track_id(
            &metadata_url,
        )?;

    let response: ItunesResponse = get_json(
        client,
        client
            .get("https://itunes.apple.com/lookup")
            .query(&[
                ("id", track_id.as_str()),
                ("country", "FR"),
                ("entity", "song"),
            ]),
        "le catalogue Apple",
    )
    .await?;

    let apple_track = response
        .results
        .into_iter()
        .find(|result| {
            result.kind.as_deref() == Some("song")
                || (
                    result.wrapper_type.as_deref()
                        == Some("track")
                    && result.track_name.is_some()
                )
        })
        .ok_or_else(|| {
            "Apple Music n’a pas renvoyé le morceau demandé."
                .to_string()
        })?;

    let artist =
        apple_track.artist_name.clone()
            .unwrap_or_default();

    let title =
        apple_track.track_name.clone()
            .unwrap_or_default();

    if artist.is_empty() || title.is_empty() {
        return Err(
            "Apple Music n’a pas renvoyé suffisamment d’informations pour ce morceau."
                .to_string(),
        );
    }

    Ok(ImportedTrack {
        original_url: original_url.to_string(),
        platform: "appleMusic".to_string(),
        artist,
        title,

        year: apple_track
            .release_date
            .as_deref()
            .map(extract_year)
            .unwrap_or_default(),

        cover_url: apple_track
            .artwork_url_100
            .as_deref()
            .map(high_resolution_artwork)
            .unwrap_or_default(),

        preview_url:
            apple_track.preview_url.unwrap_or_default(),

        links: ImportedTrackLinks {
            apple_music: apple_track
                .track_view_url
                .unwrap_or_else(|| {
                    metadata_url.clone()
                }),

            ..ImportedTrackLinks::default()
        },
    })
}


const MAX_COVER_SIZE: usize = 15 * 1024 * 1024;

fn simplify_cover_character(
    character: char,
) -> Option<char> {
    match character {
        'à' | 'á' | 'â' | 'ä' | 'ã'
        | 'å' | 'À' | 'Á' | 'Â' | 'Ä'
        | 'Ã' | 'Å' => Some('a'),

        'ç' | 'Ç' => Some('c'),

        'è' | 'é' | 'ê' | 'ë' | 'È'
        | 'É' | 'Ê' | 'Ë' => Some('e'),

        'ì' | 'í' | 'î' | 'ï' | 'Ì'
        | 'Í' | 'Î' | 'Ï' => Some('i'),

        'ñ' | 'Ñ' => Some('n'),

        'ò' | 'ó' | 'ô' | 'ö' | 'õ'
        | 'Ò' | 'Ó' | 'Ô' | 'Ö'
        | 'Õ' => Some('o'),

        'ù' | 'ú' | 'û' | 'ü' | 'Ù'
        | 'Ú' | 'Û' | 'Ü' => Some('u'),

        'ý' | 'ÿ' | 'Ý' => Some('y'),

        'œ' | 'Œ' => Some('o'),

        character
            if character.is_ascii_alphanumeric() =>
        {
            Some(
                character
                    .to_ascii_lowercase(),
            )
        }

        character
            if character.is_whitespace()
                || character == '-'
                || character == '_'
                || character == '/'
                || character == '&' =>
        {
            Some('-')
        }

        _ => None,
    }
}

fn slugify_cover_name(value: &str) -> String {
    let mut slug =
        String::with_capacity(
            value.len(),
        );

    let mut previous_was_dash = false;

    for character in value.chars() {
        let Some(clean_character) =
            simplify_cover_character(character)
        else {
            continue;
        };

        if clean_character == '-' {
            if !slug.is_empty()
                && !previous_was_dash
            {
                slug.push('-');
                previous_was_dash = true;
            }

            continue;
        }

        slug.push(clean_character);
        previous_was_dash = false;
    }

    slug.trim_matches('-').to_string()
}

fn cover_extension_from_content_type(
    content_type: &str,
) -> Option<&'static str> {
    let normalized =
        content_type
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_lowercase();

    match normalized.as_str() {
        "image/jpeg"
        | "image/jpg"
        | "image/pjpeg" => Some("jpg"),

        "image/png" => Some("png"),

        "image/webp" => Some("webp"),

        _ => None,
    }
}

fn cover_extension_from_url(
    cover_url: &str,
) -> Option<&'static str> {
    let parsed_url =
        Url::parse(cover_url).ok()?;

    let extension = Path::new(
        parsed_url.path(),
    )
    .extension()?
    .to_str()?
    .to_lowercase();

    match extension.as_str() {
        "jpg" | "jpeg" => Some("jpg"),
        "png" => Some("png"),
        "webp" => Some("webp"),
        _ => None,
    }
}

#[tauri::command]
async fn download_cover(
    project_path: String,
    cover_url: String,
    artist: String,
    title: String,
) -> Result<String, String> {
    let clean_project_path =
        project_path.trim();

    let clean_cover_url =
        cover_url.trim();

    if clean_project_path.is_empty() {
        return Err(
            "Aucun projet FishBomb n’est sélectionné."
                .to_string(),
        );
    }

    if clean_cover_url.is_empty() {
        return Err(
            "Aucune pochette n’a été trouvée pour ce morceau."
                .to_string(),
        );
    }

    let project_directory =
        PathBuf::from(clean_project_path);

    if !project_directory.exists() {
        return Err(
            "Le dossier FishBomb sélectionné n’existe plus."
                .to_string(),
        );
    }

    let parsed_url =
        Url::parse(clean_cover_url)
            .map_err(|_| {
                "L’adresse de la pochette est invalide."
                    .to_string()
            })?;

    if parsed_url.scheme() != "https"
        && parsed_url.scheme() != "http"
    {
        return Err(
            "La pochette doit provenir d’une adresse HTTP ou HTTPS."
                .to_string(),
        );
    }

    let client =
        reqwest::Client::builder()
            .timeout(
                Duration::from_secs(30),
            )
            .user_agent(
                "Bomb Manager/0.1 FishBomb cover downloader",
            )
            .build()
            .map_err(|error| {
                format!(
                    "Impossible de préparer le téléchargement : {error}"
                )
            })?;

    let response = client
        .get(parsed_url)
        .send()
        .await
        .map_err(|error| {
            format!(
                "Impossible de télécharger la pochette : {error}"
            )
        })?;

    let status =
        response.status();

    if !status.is_success() {
        return Err(format!(
            "Le serveur de la pochette a renvoyé l’erreur HTTP {status}."
        ));
    }

    if let Some(content_length) =
        response.content_length()
    {
        if content_length
            > MAX_COVER_SIZE as u64
        {
            return Err(
                "La pochette dépasse la taille maximale autorisée de 15 Mo."
                    .to_string(),
            );
        }
    }

    let content_type = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| {
            value.to_str().ok()
        })
        .unwrap_or_default()
        .to_string();

    let extension =
        cover_extension_from_content_type(
            &content_type,
        )
        .or_else(|| {
            cover_extension_from_url(
                clean_cover_url,
            )
        })
        .ok_or_else(|| {
            format!(
                "Le format de la pochette n’est pas pris en charge ({content_type})."
            )
        })?;

    let image_bytes = response
        .bytes()
        .await
        .map_err(|error| {
            format!(
                "Impossible de lire la pochette téléchargée : {error}"
            )
        })?;

    if image_bytes.is_empty() {
        return Err(
            "La pochette téléchargée est vide."
                .to_string(),
        );
    }

    if image_bytes.len()
        > MAX_COVER_SIZE
    {
        return Err(
            "La pochette dépasse la taille maximale autorisée de 15 Mo."
                .to_string(),
        );
    }

    let base_name = slugify_cover_name(
        &format!(
            "{} {}",
            artist.trim(),
            title.trim(),
        ),
    );

    let safe_name =
        if base_name.is_empty() {
            "bomb-cover".to_string()
        } else {
            base_name
        };

    let cover_folder =
        project_directory
            .join("assets")
            .join("covers");

    fs::create_dir_all(
        &cover_folder,
    )
    .map_err(|error| {
        format!(
            "Impossible de créer assets/covers : {error}"
        )
    })?;

    let file_name =
        format!(
            "{safe_name}.{extension}"
        );

    let final_path =
        cover_folder.join(
            &file_name,
        );

    let temporary_path =
        cover_folder.join(
            format!(
                ".{safe_name}.{extension}.tmp"
            ),
        );

    fs::write(
        &temporary_path,
        &image_bytes,
    )
    .map_err(|error| {
        format!(
            "Impossible d’enregistrer temporairement la pochette : {error}"
        )
    })?;

    if final_path.exists() {
        fs::remove_file(
            &final_path,
        )
        .map_err(|error| {
            let _ =
                fs::remove_file(
                    &temporary_path,
                );

            format!(
                "Impossible de remplacer l’ancienne pochette : {error}"
            )
        })?;
    }

    fs::rename(
        &temporary_path,
        &final_path,
    )
    .map_err(|error| {
        let _ =
            fs::remove_file(
                &temporary_path,
            );

        format!(
            "Impossible de finaliser la pochette : {error}"
        )
    })?;

    Ok(format!(
        "assets/covers/{file_name}"
    ))
}

#[tauri::command]
async fn import_track_metadata(
    url: String,
) -> Result<ImportedTrack, String> {
    let clean_url =
        url.trim().to_string();

    if clean_url.is_empty() {
        return Err(
            "Aucun lien n’a été fourni."
                .to_string(),
        );
    }

    let platform =
        detect_platform_from_url(&clean_url)?;

    let client = create_http_client()?;

    let mut imported_track =
        match platform.as_str() {
            "spotify" => {
                import_spotify_track(
                    &client,
                    &clean_url,
                )
                .await?
            }

            "deezer" => {
                import_deezer_track(
                    &client,
                    &clean_url,
                )
                .await?
            }

            "appleMusic" => {
                import_apple_track(
                    &client,
                    &clean_url,
                )
                .await?
            }

            _ => {
                return Err(
                    "Plateforme musicale non prise en charge."
                        .to_string(),
                );
            }
        };

    enrich_links_with_songlink(
        &client,
        &mut imported_track,
    )
    .await;

    Ok(imported_track)
}

#[tauri::command]
fn read_bombs(
    project_path: String,
) -> Result<Vec<Bomb>, String> {
    let bombs_path =
        get_bombs_path(&project_path);

    if !bombs_path.exists() {
        return Err(format!(
            "Impossible de trouver le fichier : {}",
            bombs_path.display()
        ));
    }

    let contents =
        fs::read_to_string(&bombs_path)
            .map_err(|error| {
                format!(
                    "Impossible de lire bombs.json : {error}"
                )
            })?;

    let bombs: Vec<Bomb> =
        serde_json::from_str(&contents)
            .map_err(|error| {
                format!(
                    "Le fichier bombs.json est invalide : {error}"
                )
            })?;

    Ok(bombs)
}

#[tauri::command]
fn write_bombs(
    project_path: String,
    bombs: Vec<Bomb>,
) -> Result<(), String> {
    let bombs_path =
        get_bombs_path(&project_path);

    if !bombs_path.exists() {
        return Err(format!(
            "Impossible de trouver le fichier : {}",
            bombs_path.display()
        ));
    }

    let data_folder = bombs_path
        .parent()
        .ok_or(
            "Impossible de trouver le dossier data.",
        )?;

    let backup_path =
        data_folder.join(
            "bombs.backup.json",
        );

    fs::copy(
        &bombs_path,
        &backup_path,
    )
    .map_err(|error| {
        format!(
            "Impossible de créer bombs.backup.json : {error}"
        )
    })?;

    let json =
        serde_json::to_string_pretty(&bombs)
            .map_err(|error| {
                format!(
                    "Impossible de préparer le JSON : {error}"
                )
            })?;

    fs::write(
        &bombs_path,
        format!("{json}\n"),
    )
    .map_err(|error| {
        format!(
            "Impossible d’enregistrer bombs.json : {error}"
        )
    })?;

    Ok(())
}

#[tauri::command]
fn publish_site(
    project_path: String,
) -> Result<PublishResult, String> {
    let project_directory =
        PathBuf::from(&project_path);

    if !project_directory.exists() {
        return Err(
            "Le dossier FishBomb sélectionné n’existe plus."
                .to_string(),
        );
    }

    let git_directory =
        project_directory.join(".git");

    if !git_directory.exists() {
        return Err(
            "Le dossier sélectionné n’est pas le dépôt Git FishBomb."
                .to_string(),
        );
    }

    run_git(
        &project_directory,
        &[
            "rev-parse",
            "--is-inside-work-tree",
        ],
    )
    .map_err(|error| {
        format!(
            "Impossible de vérifier le dépôt Git : {error}"
        )
    })?;

    let branch = run_git(
        &project_directory,
        &[
            "branch",
            "--show-current",
        ],
    )
    .map_err(|error| {
        format!(
            "Impossible de déterminer la branche Git : {error}"
        )
    })?;

    if branch.trim().is_empty() {
        return Err(
            "Impossible de publier : aucune branche Git active."
                .to_string(),
        );
    }

    run_git(
        &project_directory,
        &["add", "--all"],
    )
    .map_err(|error| {
        format!(
            "Impossible de préparer les fichiers : {error}"
        )
    })?;

    let staged_status =
        Command::new(git_program())
            .args([
                "diff",
                "--cached",
                "--quiet",
            ])
            .current_dir(
                &project_directory,
            )
            .status()
            .map_err(|error| {
                format!(
                    "Impossible de vérifier les modifications : {error}"
                )
            })?;

    let commit_created =
        !staged_status.success();

    if commit_created {
        run_git(
            &project_directory,
            &[
                "commit",
                "-m",
                "Mise à jour du catalogue via Bomb Manager",
            ],
        )
        .map_err(|error| {
            format!(
                "Impossible de créer le commit Git : {error}"
            )
        })?;
    }

    run_git(
        &project_directory,
        &[
            "push",
            "origin",
            branch.trim(),
        ],
    )
    .map_err(|error| {
        format!(
            "Impossible de publier sur GitHub : {error}"
        )
    })?;

    let message = if commit_created {
        "Les modifications ont été envoyées sur GitHub. Netlify va maintenant actualiser Fishbomb.fr."
    } else {
        "Aucune nouvelle modification locale. Le dépôt GitHub est déjà à jour."
    };

    Ok(PublishResult {
        message: message.to_string(),
        commit_created,
        branch: branch
            .trim()
            .to_string(),
    })
}

#[cfg_attr(
    mobile,
    tauri::mobile_entry_point
)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_opener::init(),
        )
        .plugin(
            tauri_plugin_dialog::init(),
        )
        .invoke_handler(
            tauri::generate_handler![
                read_bombs,
                write_bombs,
                publish_site,
                import_track_metadata,
                download_cover
            ],
        )
        .run(
            tauri::generate_context!(),
        )
        .expect(
            "Erreur pendant le lancement de Bomb Manager",
        );
}
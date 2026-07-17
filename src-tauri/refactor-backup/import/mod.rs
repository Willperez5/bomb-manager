mod apple;
mod deezer;
mod spotify;
mod utils;

use crate::models::ImportedTrack;

use apple::import_apple_track;
use deezer::import_deezer_track;
use spotify::import_spotify_track;

use utils::{
    create_http_client,
    detect_platform_from_url,
};

#[tauri::command]
pub(crate) async fn import_track_metadata(
    url: String,
) -> Result<ImportedTrack, String> {
    let clean_url = url.trim().to_string();

    if clean_url.is_empty() {
        return Err(
            "Aucun lien n’a été fourni."
                .to_string(),
        );
    }

    let platform =
        detect_platform_from_url(
            &clean_url,
        )?;

    let client =
        create_http_client()?;

    match platform.as_str() {
        "spotify" => {
            import_spotify_track(
                &client,
                &clean_url,
            )
            .await
        }

        "deezer" => {
            import_deezer_track(
                &client,
                &clean_url,
            )
            .await
        }

        "appleMusic" => {
            import_apple_track(
                &client,
                &clean_url,
            )
            .await
        }

        _ => Err(
            "Plateforme musicale non prise en charge."
                .to_string(),
        ),
    }
}
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

use reqwest::header::CONTENT_TYPE;
use url::Url;

const MAX_COVER_SIZE: usize =
    15 * 1024 * 1024;

fn simplify_character(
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
            if character
                .is_ascii_alphanumeric() =>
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

fn slugify(value: &str) -> String {
    let mut slug =
        String::with_capacity(
            value.len(),
        );

    let mut previous_was_dash = false;

    for character in value.chars() {
        let Some(clean_character) =
            simplify_character(character)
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

fn extension_from_content_type(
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

fn extension_from_url(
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

fn get_cover_folder(
    project_path: &str,
) -> PathBuf {
    PathBuf::from(project_path)
        .join("assets")
        .join("covers")
}

#[tauri::command]
pub(crate) async fn download_cover(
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
        extension_from_content_type(
            &content_type,
        )
        .or_else(|| {
            extension_from_url(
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

    let base_name = slugify(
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
        get_cover_folder(
            clean_project_path,
        );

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
                ".{safe_name}.tmp"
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
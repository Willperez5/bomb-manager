use std::fs;

use std::path::PathBuf;

use crate::models::Bomb;

fn get_bombs_path(
    project_path: &str,
) -> PathBuf {
    PathBuf::from(project_path)
        .join("data")
        .join("bombs.json")
}

#[tauri::command]
pub(crate) fn read_bombs(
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
pub(crate) fn write_bombs(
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
        serde_json::to_string_pretty(
            &bombs,
        )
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
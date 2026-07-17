use std::path::{
    Path,
    PathBuf,
};

use std::process::Command;

use crate::models::PublishResult;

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
    let output =
        Command::new(git_program())
            .args(arguments)
            .current_dir(project_path)
            .output()
            .map_err(|error| {
                format!(
                    "Impossible de lancer Git : {error}"
                )
            })?;

    let stdout =
        String::from_utf8_lossy(
            &output.stdout,
        )
        .trim()
        .to_string();

    let stderr =
        String::from_utf8_lossy(
            &output.stderr,
        )
        .trim()
        .to_string();

    if output.status.success() {
        if !stdout.is_empty() {
            Ok(stdout)
        } else {
            Ok(stderr)
        }
    } else {
        let details =
            if !stderr.is_empty() {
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

#[tauri::command]
pub(crate) fn publish_site(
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

    let message =
        if commit_created {
            "Les modifications ont été envoyées sur GitHub. Netlify va maintenant actualiser Fishbomb.fr."
        } else {
            "Aucune nouvelle modification locale. Le dépôt GitHub est déjà à jour."
        };

    Ok(PublishResult {
        message: message.to_string(),

        commit_created,

        branch:
            branch.trim().to_string(),
    })
}
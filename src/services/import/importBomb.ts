import {
  invoke,
} from "@tauri-apps/api/core";

import type {
  ImportedBomb,
} from "../../types/ImportedBomb";

export async function importBomb(
  url: string,
): Promise<ImportedBomb> {
  const cleanUrl = url.trim();

  if (!cleanUrl) {
    throw new Error(
      "Aucun lien n’a été fourni.",
    );
  }

  return invoke<ImportedBomb>(
    "import_track_metadata",
    {
      url: cleanUrl,
    },
  );
}
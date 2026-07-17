import {
  FormEvent,
  MouseEvent,
  useEffect,
  useRef,
  useState,
} from "react";

import {
  detectPlatform,
  type MusicPlatformDetails,
} from "../services/detectPlatform";

import {
  importBomb,
} from "../services/import/importBomb";

import type {
  ImportedBomb,
} from "../types/ImportedBomb";

type ImportBombModalProps = {
  isOpen: boolean;
  onClose: () => void;
  onImport: (
    importedBomb: ImportedBomb,
  ) => Promise<void>;
};

type ImportState =
  | "idle"
  | "analyzing"
  | "loading"
  | "preview"
  | "saving";

function ImportBombModal({
  isOpen,
  onClose,
  onImport,
}: ImportBombModalProps) {
  const [importUrl, setImportUrl] =
    useState("");

  const [
    validationError,
    setValidationError,
  ] = useState("");

  const [importState, setImportState] =
    useState<ImportState>("idle");

  const [
    detectedPlatform,
    setDetectedPlatform,
  ] =
    useState<MusicPlatformDetails | null>(
      null,
    );

  const [
    importedBomb,
    setImportedBomb,
  ] =
    useState<ImportedBomb | null>(null);

  const inputRef =
    useRef<HTMLInputElement>(null);

  const analysisTimeoutRef =
    useRef<number | null>(null);

  const requestIdRef =
    useRef(0);

  const importStateRef =
    useRef<ImportState>("idle");

  function updateImportState(
    state: ImportState,
  ) {
    importStateRef.current = state;
    setImportState(state);
  }

  function clearTimers() {
    if (
      analysisTimeoutRef.current !== null
    ) {
      window.clearTimeout(
        analysisTimeoutRef.current,
      );

      analysisTimeoutRef.current = null;
    }
  }

  function resetModal() {
    requestIdRef.current += 1;

    clearTimers();

    setImportUrl("");
    setValidationError("");
    setDetectedPlatform(null);
    setImportedBomb(null);

    updateImportState("idle");
  }

  function closeModal() {
    resetModal();
    onClose();
  }

  function handleBackdropClick(
    event: MouseEvent<HTMLDivElement>,
  ) {
    const canClose =
      importStateRef.current === "idle" ||
      importStateRef.current === "preview";

    if (
      event.target === event.currentTarget &&
      canClose
    ) {
      closeModal();
    }
  }

  async function retrieveTrack(
    cleanUrl: string,
    requestId: number,
  ) {
    try {
      updateImportState("loading");

      const result =
        await importBomb(cleanUrl);

      if (
        requestId !==
        requestIdRef.current
      ) {
        return;
      }

      setImportedBomb(result);
      updateImportState("preview");
    } catch (importError) {
      if (
        requestId !==
        requestIdRef.current
      ) {
        return;
      }

      setImportedBomb(null);
      updateImportState("idle");

      const errorMessage =
        importError instanceof Error
          ? importError.message
          : String(importError);

      setValidationError(errorMessage);

      window.setTimeout(() => {
        inputRef.current?.focus();
      }, 0);
    }
  }

  function handleSubmit(
    event: FormEvent<HTMLFormElement>,
  ) {
    event.preventDefault();

    if (
      importStateRef.current !== "idle"
    ) {
      return;
    }

    const cleanUrl = importUrl.trim();

    if (!cleanUrl) {
      setValidationError(
        "Colle d’abord un lien Spotify, Deezer ou Apple Music.",
      );

      return;
    }

    const platform =
      detectPlatform(cleanUrl);

    if (!platform) {
      setValidationError(
        "Ce lien n’est pas reconnu. Utilise un lien Spotify, Deezer ou Apple Music.",
      );

      return;
    }

    setValidationError("");
    setImportedBomb(null);
    setDetectedPlatform(platform);

    updateImportState("analyzing");

    requestIdRef.current += 1;

    const requestId =
      requestIdRef.current;

    analysisTimeoutRef.current =
      window.setTimeout(() => {
        analysisTimeoutRef.current = null;

        void retrieveTrack(
          cleanUrl,
          requestId,
        );
      }, 550);
  }

  async function confirmImport() {
    if (!importedBomb) {
      return;
    }

    setValidationError("");
    updateImportState("saving");

    try {
      await onImport(importedBomb);
      resetModal();
    } catch (importError) {
      const errorMessage =
        importError instanceof Error
          ? importError.message
          : String(importError);

      setValidationError(errorMessage);
      updateImportState("preview");
    }
  }

  function restartImport() {
    requestIdRef.current += 1;

    clearTimers();

    setImportedBomb(null);
    setValidationError("");
    setDetectedPlatform(null);

    updateImportState("idle");

    window.setTimeout(() => {
      inputRef.current?.focus();
      inputRef.current?.select();
    }, 0);
  }

  useEffect(() => {
    if (!isOpen) {
      clearTimers();
      return;
    }

    resetModal();

    document.body.classList.add(
      "modal-is-open",
    );

    const focusTimeout =
      window.setTimeout(() => {
        inputRef.current?.focus();
      }, 50);

    function handleKeyDown(
      event: KeyboardEvent,
    ) {
      const canClose =
        importStateRef.current === "idle" ||
        importStateRef.current ===
          "preview";

      if (
        event.key === "Escape" &&
        canClose
      ) {
        closeModal();
      }
    }

    window.addEventListener(
      "keydown",
      handleKeyDown,
    );

    return () => {
      window.clearTimeout(
        focusTimeout,
      );

      requestIdRef.current += 1;

      clearTimers();

      window.removeEventListener(
        "keydown",
        handleKeyDown,
      );

      document.body.classList.remove(
        "modal-is-open",
      );
    };
  }, [isOpen]);

  if (!isOpen) {
    return null;
  }

  const isBusy =
    importState === "analyzing" ||
    importState === "loading" ||
    importState === "saving";

  const platformName =
    detectedPlatform?.name ?? "";

  const modalTitle = (() => {
    if (importState === "analyzing") {
      return "Analyse du lien…";
    }

    if (importState === "loading") {
      return "Récupération du morceau…";
    }

    if (importState === "saving") {
      return "Téléchargement de la pochette…";
    }

    if (importState === "preview") {
      return "Bomb prête à importer";
    }

    return "Nouvelle Bomb";
  })();

  const modalDescription = (() => {
    if (importState === "analyzing") {
      return `${platformName} détecté. Bomb Manager prépare l’import.`;
    }

    if (importState === "loading") {
      return "Récupération du titre, de l’artiste, de la pochette et de l’extrait audio.";
    }

    if (importState === "saving") {
      return "Bomb Manager copie la pochette dans le projet FishBomb.";
    }

    if (importState === "preview") {
      return "Vérifie les informations récupérées avant de l’ajouter au catalogue.";
    }

    return "Colle le lien du morceau depuis Spotify, Deezer ou Apple Music.";
  })();

  return (
    <div
      className="modal-backdrop"
      role="presentation"
      onMouseDown={
        handleBackdropClick
      }
    >
      <section
        className="import-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="import-modal-title"
        onMouseDown={(event) =>
          event.stopPropagation()
        }
      >
        <button
          className="modal-close-button"
          type="button"
          onClick={closeModal}
          disabled={isBusy}
          aria-label="Fermer la fenêtre"
        >
          ×
        </button>

        <div className="modal-icon">
          {importState === "analyzing"
            ? "🔍"
            : importState === "loading"
              ? "⬇️"
              : importState === "saving"
                ? "💾"
                : importState === "preview"
                  ? "💣"
                  : "🎵"}
        </div>

        <h2 id="import-modal-title">
          {modalTitle}
        </h2>

        <p className="modal-description">
          {modalDescription}
        </p>

        {importState !== "preview" && (
          <div className="platform-hints">
            <span>Spotify</span>
            <span>Deezer</span>
            <span>Apple Music</span>
          </div>
        )}

        {importState === "preview" &&
        importedBomb ? (
          <div
            style={{
              marginTop: "20px",
            }}
          >
            <div
              style={{
                display: "grid",
                gridTemplateColumns:
                  "120px minmax(0, 1fr)",
                gap: "18px",
                alignItems: "center",
                padding: "16px",
                border:
                  "1px solid rgba(255, 255, 255, 0.1)",
                borderRadius: "14px",
                background:
                  "rgba(255, 255, 255, 0.035)",
              }}
            >
              <div
                style={{
                  width: "120px",
                  height: "120px",
                  overflow: "hidden",
                  borderRadius: "12px",
                  background:
                    "rgba(255, 255, 255, 0.05)",
                  display: "flex",
                  alignItems: "center",
                  justifyContent:
                    "center",
                }}
              >
                {importedBomb.coverUrl ? (
                  <img
                    src={
                      importedBomb.coverUrl
                    }
                    alt={`Pochette de ${importedBomb.title}`}
                    style={{
                      display: "block",
                      width: "100%",
                      height: "100%",
                      objectFit: "cover",
                    }}
                  />
                ) : (
                  <span
                    style={{
                      fontSize: "34px",
                    }}
                  >
                    💣
                  </span>
                )}
              </div>

              <div
                style={{
                  minWidth: 0,
                }}
              >
                <p
                  style={{
                    margin: 0,
                    fontSize: "12px",
                    fontWeight: 800,
                    textTransform:
                      "uppercase",
                    letterSpacing:
                      "0.08em",
                    opacity: 0.58,
                  }}
                >
                  {platformName}
                </p>

                <h3
                  style={{
                    margin:
                      "7px 0 4px",
                    fontSize: "20px",
                    lineHeight: 1.2,
                    overflowWrap:
                      "anywhere",
                  }}
                >
                  {importedBomb.title}
                </h3>

                <p
                  style={{
                    margin: 0,
                    fontSize: "15px",
                    opacity: 0.78,
                    overflowWrap:
                      "anywhere",
                  }}
                >
                  {importedBomb.artist}

                  {importedBomb.year
                    ? ` · ${importedBomb.year}`
                    : ""}
                </p>
              </div>
            </div>

            {importedBomb.previewUrl ? (
              <div
                style={{
                  marginTop: "14px",
                  padding: "14px",
                  borderRadius: "12px",
                  background:
                    "rgba(97, 214, 144, 0.08)",
                  border:
                    "1px solid rgba(97, 214, 144, 0.22)",
                }}
              >
                <p
                  style={{
                    margin:
                      "0 0 10px",
                    fontSize: "13px",
                    fontWeight: 800,
                  }}
                >
                  🎧 Extrait audio disponible
                </p>

                <audio
                  controls
                  preload="none"
                  src={
                    importedBomb.previewUrl
                  }
                  style={{
                    display: "block",
                    width: "100%",
                    height: "36px",
                  }}
                >
                  Ton navigateur ne peut pas
                  lire cet extrait.
                </audio>
              </div>
            ) : (
              <div
                style={{
                  marginTop: "14px",
                  padding: "12px",
                  borderRadius: "12px",
                  textAlign: "center",
                  fontSize: "13px",
                  background:
                    "rgba(255, 255, 255, 0.035)",
                  border:
                    "1px solid rgba(255, 255, 255, 0.08)",
                  opacity: 0.72,
                }}
              >
                Aucun extrait audio trouvé
                pour ce morceau.
              </div>
            )}

            <div
              style={{
                marginTop: "14px",
                display: "grid",
                gap: "7px",
                padding: "12px 14px",
                borderRadius: "12px",
                background:
                  "rgba(255, 255, 255, 0.025)",
                fontSize: "12px",
              }}
            >
              <span>
                {importedBomb.links.spotify
                  ? "✓"
                  : "○"}{" "}
                Spotify
              </span>

              <span>
                {importedBomb.links.deezer
                  ? "✓"
                  : "○"}{" "}
                Deezer
              </span>

              <span>
                {importedBomb.links.appleMusic
                  ? "✓"
                  : "○"}{" "}
                Apple Music
              </span>
            </div>

            {validationError && (
              <p
                style={{
                  marginTop: "14px",
                  padding: "11px 13px",
                  borderRadius: "10px",
                  color: "var(--danger)",
                  background:
                    "rgba(255, 80, 80, 0.08)",
                  border:
                    "1px solid rgba(255, 80, 80, 0.22)",
                  fontSize: "12px",
                  lineHeight: 1.45,
                }}
              >
                {validationError}
              </p>
            )}

            <div className="modal-actions">
              <button
                className="modal-cancel-button"
                type="button"
                onClick={restartImport}
                disabled={isBusy}
              >
                Changer de lien
              </button>

              <button
                className="modal-import-button"
                type="button"
                onClick={confirmImport}
                disabled={isBusy}
              >
                {importState === "saving"
                  ? "Téléchargement…"
                  : "Ajouter au catalogue"}
              </button>
            </div>
          </div>
        ) : (
          <form
            className="import-form"
            onSubmit={handleSubmit}
          >
            <label htmlFor="import-url">
              Lien du morceau
            </label>

            <input
              ref={inputRef}
              id="import-url"
              type="text"
              inputMode="url"
              value={importUrl}
              disabled={isBusy}
              onChange={(event) => {
                setImportUrl(
                  event.target.value,
                );

                if (validationError) {
                  setValidationError("");
                }
              }}
              placeholder="https://..."
              autoComplete="off"
            />

            {validationError && (
              <p
                style={{
                  marginTop: "9px",
                  color: "var(--danger)",
                  fontSize: "12px",
                  lineHeight: 1.4,
                }}
              >
                {validationError}
              </p>
            )}

            {importState ===
              "analyzing" && (
              <div
                style={{
                  marginTop: "14px",
                  padding: "12px",
                  border:
                    "1px solid rgba(255, 79, 160, 0.25)",
                  borderRadius: "10px",
                  background:
                    "rgba(255, 79, 160, 0.07)",
                  color:
                    "var(--accent)",
                  fontSize: "13px",
                  fontWeight: 700,
                  textAlign: "center",
                }}
              >
                ✓ {platformName} détecté
              </div>
            )}

            {importState ===
              "loading" && (
              <div
                style={{
                  marginTop: "14px",
                  padding: "14px",
                  border:
                    "1px solid rgba(255, 79, 160, 0.25)",
                  borderRadius: "10px",
                  background:
                    "rgba(255, 79, 160, 0.07)",
                  color:
                    "var(--accent)",
                  fontSize: "13px",
                  fontWeight: 700,
                  textAlign: "center",
                  lineHeight: 1.65,
                }}
              >
                📖 Lecture des
                métadonnées…
                <br />
                🖼 Recherche de la
                pochette…
                <br />
                🎧 Recherche de
                l’extrait…
              </div>
            )}

            <div className="modal-actions">
              <button
                className="modal-cancel-button"
                type="button"
                onClick={closeModal}
                disabled={isBusy}
              >
                Annuler
              </button>

              <button
                className="modal-import-button"
                type="submit"
                disabled={isBusy}
              >
                {importState ===
                "analyzing"
                  ? "Analyse…"
                  : importState ===
                      "loading"
                    ? "Récupération…"
                    : "Importer"}
              </button>
            </div>
          </form>
        )}

        <p className="modal-help">
          V6.9 — recherche automatique
          sur Spotify, Deezer et Apple Music.
        </p>
      </section>
    </div>
  );
}

export default ImportBombModal;
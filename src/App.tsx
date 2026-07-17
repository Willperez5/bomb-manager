import {
  useEffect,
  useMemo,
  useState,
} from "react";

import {
  DndContext,
  KeyboardSensor,
  PointerSensor,
  closestCenter,
  useSensor,
  useSensors,
} from "@dnd-kit/core";

import type {
  DragEndEvent,
} from "@dnd-kit/core";

import {
  SortableContext,
  arrayMove,
  sortableKeyboardCoordinates,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";

import {
  convertFileSrc,
  invoke,
} from "@tauri-apps/api/core";

import {
  open,
} from "@tauri-apps/plugin-dialog";

import "./App.css";

import BombCard from "./components/BombCard";
import ImportBombModal from "./components/ImportBombModal";

import type {
  Bomb,
} from "./types/Bomb";

import type {
  ImportedBomb,
} from "./types/ImportedBomb";

type PublicationState =
  | "unknown"
  | "dirty"
  | "published";

type PublishResult = {
  message: string;
  commitCreated: boolean;
  branch: string;
};

const PROJECT_STORAGE_KEY =
  "fishbomb-project-path";

function App() {
  const [bombs, setBombs] =
    useState<Bomb[]>([]);

  const [projectPath, setProjectPath] =
    useState("");

  const [search, setSearch] =
    useState("");

  const [
    selectedBombId,
    setSelectedBombId,
  ] = useState<string | null>(null);

  const [loading, setLoading] =
    useState(false);

  const [saving, setSaving] =
    useState(false);

  const [publishing, setPublishing] =
    useState(false);

  const [hasChanges, setHasChanges] =
    useState(false);

  const [
    publicationState,
    setPublicationState,
  ] =
    useState<PublicationState>(
      "unknown",
    );

  const [error, setError] =
    useState("");

  const [
    successMessage,
    setSuccessMessage,
  ] = useState("");

  const [
    importModalOpen,
    setImportModalOpen,
  ] = useState(false);

  const sensors = useSensors(
    useSensor(PointerSensor, {
      activationConstraint: {
        distance: 6,
      },
    }),

    useSensor(KeyboardSensor, {
      coordinateGetter:
        sortableKeyboardCoordinates,
    }),
  );

  function markAsChanged() {
    setHasChanges(true);
    setPublicationState("dirty");
    setSuccessMessage("");
  }

  async function loadBombs(
    path: string,
  ) {
    setLoading(true);
    setError("");
    setSuccessMessage("");

    try {
      const loadedBombs =
        await invoke<Bomb[]>(
          "read_bombs",
          {
            projectPath: path,
          },
        );

      const normalizedBombs =
        loadedBombs.map((bomb) => ({
          ...bomb,
          id:
            bomb.id ||
            crypto.randomUUID(),
          spotify:
            bomb.spotify || "",
          deezer:
            bomb.deezer || "",
          appleMusic:
            bomb.appleMusic || "",
          previewUrl:
            bomb.previewUrl || "",
        }));

      const generatedMissingIds =
        normalizedBombs.some(
          (bomb, index) =>
            bomb.id !==
            loadedBombs[index].id,
        );

      setBombs(normalizedBombs);
      setProjectPath(path);
      setSelectedBombId(null);
      setHasChanges(
        generatedMissingIds,
      );

      setPublicationState(
        generatedMissingIds
          ? "dirty"
          : "unknown",
      );

      localStorage.setItem(
        PROJECT_STORAGE_KEY,
        path,
      );
    } catch (loadError) {
      setBombs([]);
      setSelectedBombId(null);
      setError(String(loadError));
    } finally {
      setLoading(false);
    }
  }

  async function writeCurrentBombs() {
    if (!projectPath) {
      throw new Error(
        "Aucun dossier FishBomb n’est sélectionné.",
      );
    }

    await invoke("write_bombs", {
      projectPath,
      bombs,
    });
  }

  async function saveBombs() {
    if (
      !projectPath ||
      !hasChanges
    ) {
      return;
    }

    setSaving(true);
    setError("");
    setSuccessMessage("");

    try {
      await writeCurrentBombs();

      setHasChanges(false);

      setSuccessMessage(
        "Les modifications ont été enregistrées localement.",
      );
    } catch (saveError) {
      setError(String(saveError));
    } finally {
      setSaving(false);
    }
  }

  async function publishSite() {
    if (!projectPath) {
      return;
    }

    setPublishing(true);
    setError("");
    setSuccessMessage("");

    try {
      if (hasChanges) {
        await writeCurrentBombs();
        setHasChanges(false);
      }

      const result =
        await invoke<PublishResult>(
          "publish_site",
          {
            projectPath,
          },
        );

      setPublicationState(
        "published",
      );

      setSuccessMessage(
        result.message,
      );
    } catch (publishError) {
      setPublicationState("dirty");
      setError(
        String(publishError),
      );
    } finally {
      setPublishing(false);
    }
  }

  async function chooseProject() {
    if (hasChanges) {
      const confirmed =
        window.confirm(
          "Les modifications non enregistrées seront perdues. Continuer ?",
        );

      if (!confirmed) {
        return;
      }
    }

    const selectedPath =
      await open({
        directory: true,
        multiple: false,
        title:
          "Choisis le dossier principal du site FishBomb",
      });

    if (
      typeof selectedPath ===
      "string"
    ) {
      await loadBombs(
        selectedPath,
      );
    }
  }

  function getCoverUrl(
    coverPath: string,
  ) {
    if (
      !coverPath ||
      !projectPath
    ) {
      return "";
    }

    if (
      coverPath.startsWith(
        "http://",
      ) ||
      coverPath.startsWith(
        "https://",
      )
    ) {
      return coverPath;
    }

    const cleanCoverPath =
      coverPath.replace(
        /^\/+/,
        "",
      );

    const absolutePath =
      `${projectPath}/${cleanCoverPath}`;

    return convertFileSrc(
      absolutePath,
    );
  }

  function updateSelectedBomb(
    field: keyof Bomb,
    value: string,
  ) {
    if (!selectedBombId) {
      return;
    }

    setBombs((currentBombs) =>
      currentBombs.map((bomb) =>
        bomb.id === selectedBombId
          ? {
              ...bomb,
              [field]: value,
            }
          : bomb,
      ),
    );

    markAsChanged();
  }

  function openImportModal() {
    setError("");
    setSuccessMessage("");
    setImportModalOpen(true);
  }

  function closeImportModal() {
    setImportModalOpen(false);
  }

  async function handleImportedBomb(
    importedBomb: ImportedBomb,
  ) {
    if (!projectPath) {
      throw new Error(
        "Aucun projet FishBomb n’est sélectionné.",
      );
    }

    const remoteCoverUrl =
      importedBomb.coverUrl.trim();

    if (!remoteCoverUrl) {
      throw new Error(
        "Aucune pochette n’a été trouvée pour ce morceau.",
      );
    }

    const localCoverPath =
      await invoke<string>(
        "download_cover",
        {
          projectPath,
          coverUrl: remoteCoverUrl,
          artist:
            importedBomb.artist.trim(),
          title:
            importedBomb.title.trim(),
        },
      );

    const newBombId =
      crypto.randomUUID();

    const newBomb: Bomb = {
      id: newBombId,
      artist:
        importedBomb.artist.trim(),
      title:
        importedBomb.title.trim(),
      year:
        importedBomb.year.trim(),
      cover: localCoverPath,
      spotify:
        importedBomb.links.spotify.trim(),
      deezer:
        importedBomb.links.deezer.trim(),
      appleMusic:
        importedBomb.links.appleMusic.trim(),
      previewUrl:
        importedBomb.previewUrl.trim(),
    };

    setBombs((currentBombs) => [
      newBomb,
      ...currentBombs,
    ]);

    setSearch("");
    setSelectedBombId(newBombId);
    setImportModalOpen(false);

    setHasChanges(true);
    setPublicationState("dirty");
    setError("");
    setSuccessMessage("");
  }

  function deleteSelectedBomb() {
    if (!selectedBombId) {
      return;
    }

    const selectedBomb =
      bombs.find(
        (bomb) =>
          bomb.id ===
          selectedBombId,
      );

    if (!selectedBomb) {
      return;
    }

    const bombName =
      selectedBomb.title ||
      selectedBomb.artist ||
      "cette Bomb";

    const confirmed =
      window.confirm(
        `Supprimer définitivement « ${bombName} » du catalogue ?`,
      );

    if (!confirmed) {
      return;
    }

    setBombs((currentBombs) =>
      currentBombs.filter(
        (bomb) =>
          bomb.id !==
          selectedBombId,
      ),
    );

    setSelectedBombId(null);
    markAsChanged();
  }

  async function refreshBombs() {
    if (!projectPath) {
      return;
    }

    if (hasChanges) {
      const confirmed =
        window.confirm(
          "Les modifications non enregistrées seront perdues. Continuer ?",
        );

      if (!confirmed) {
        return;
      }
    }

    await loadBombs(projectPath);
  }

  function handleDragEnd(
    event: DragEndEvent,
  ) {
    const {
      active,
      over,
    } = event;

    if (
      !over ||
      active.id === over.id
    ) {
      return;
    }

    setBombs((currentBombs) => {
      const oldIndex =
        currentBombs.findIndex(
          (bomb) =>
            bomb.id === active.id,
        );

      const newIndex =
        currentBombs.findIndex(
          (bomb) =>
            bomb.id === over.id,
        );

      if (
        oldIndex === -1 ||
        newIndex === -1
      ) {
        return currentBombs;
      }

      return arrayMove(
        currentBombs,
        oldIndex,
        newIndex,
      );
    });

    markAsChanged();
  }

  useEffect(() => {
    const savedPath =
      localStorage.getItem(
        PROJECT_STORAGE_KEY,
      );

    if (savedPath) {
      loadBombs(savedPath);
    }
  }, []);

  const filteredBombs =
    useMemo(() => {
      const query =
        search
          .trim()
          .toLowerCase();

      if (!query) {
        return bombs;
      }

      return bombs.filter(
        (bomb) => {
          const searchableText = [
            bomb.artist,
            bomb.title,
            bomb.year,
          ]
            .join(" ")
            .toLowerCase();

          return searchableText.includes(
            query,
          );
        },
      );
    }, [bombs, search]);

  const selectedBomb =
    bombs.find(
      (bomb) =>
        bomb.id ===
        selectedBombId,
    ) ?? null;

  const canReorder =
    search.trim() === "" &&
    bombs.length > 1;

  const publicationLabel = (() => {
    if (publishing) {
      return "Publication en cours…";
    }

    if (
      publicationState === "dirty"
    ) {
      return "Modifications non publiées";
    }

    if (
      publicationState ===
      "published"
    ) {
      return "Fishbomb.fr est à jour";
    }

    return "État de publication inconnu";
  })();

  return (
    <div className="app">
      <header className="header">
        <div>
          <div className="app-title-line">
            <h1>
              💣 Bomb Manager
            </h1>

            <span
              className={`publication-status ${publicationState}`}
            >
              <span className="status-dot" />

              {publicationLabel}
            </span>
          </div>

          <p className="project-path">
            {projectPath ||
              "Aucun dossier FishBomb sélectionné"}
          </p>
        </div>

        <div className="header-actions">
          <button
            className="secondary-button"
            type="button"
            onClick={
              chooseProject
            }
            disabled={publishing}
          >
            Choisir le dossier
          </button>

          <button
            className="secondary-button"
            type="button"
            onClick={
              saveBombs
            }
            disabled={
              !projectPath ||
              !hasChanges ||
              saving ||
              publishing
            }
          >
            {saving
              ? "Enregistrement…"
              : "Enregistrer"}
          </button>

          <button
            className="publish-button"
            type="button"
            onClick={
              publishSite
            }
            disabled={
              !projectPath ||
              saving ||
              publishing
            }
          >
            {publishing
              ? "Publication…"
              : "☁ Publier"}
          </button>
        </div>
      </header>

      {successMessage && (
        <section className="success-panel">
          ✓ {successMessage}
        </section>
      )}

      {!projectPath &&
        !loading && (
          <section className="welcome-panel">
            <div className="welcome-icon">
              💣
            </div>

            <h2>
              Connecte ton catalogue
              FishBomb
            </h2>

            <p>
              Choisis le dossier
              principal contenant
              <code>
                {" "}
                data/bombs.json
              </code>
              .
            </p>

            <button
              className="welcome-button"
              type="button"
              onClick={
                chooseProject
              }
            >
              Choisir le dossier
              FishBomb
            </button>
          </section>
        )}

      {loading && (
        <section className="status-panel">
          Chargement du catalogue…
        </section>
      )}

      {error && (
        <section className="error-panel">
          <strong>
            Une erreur est survenue.
          </strong>

          <span>{error}</span>

          <button
            type="button"
            onClick={() =>
              setError("")
            }
          >
            Fermer
          </button>
        </section>
      )}

      {projectPath &&
        !loading && (
          <>
            <section className="toolbar">
              <input
                className="search"
                type="search"
                value={search}
                onChange={(event) =>
                  setSearch(
                    event.target
                      .value,
                  )
                }
                placeholder="Rechercher une Bomb…"
              />

              <button
                className="add-button"
                type="button"
                onClick={
                  openImportModal
                }
              >
                + Nouvelle Bomb
              </button>
            </section>

            <section className="catalogue-summary">
              <div className="summary-left">
                <span>
                  {
                    filteredBombs.length
                  }{" "}
                  Bomb
                  {filteredBombs.length >
                  1
                    ? "s"
                    : ""}
                </span>

                {!canReorder &&
                  search.trim() !==
                    "" && (
                    <span className="reorder-warning">
                      Efface la
                      recherche pour
                      réordonner
                    </span>
                  )}

                {hasChanges && (
                  <span className="unsaved-warning">
                    Modifications non
                    enregistrées
                  </span>
                )}
              </div>

              <button
                className="refresh-button"
                type="button"
                onClick={
                  refreshBombs
                }
                disabled={
                  publishing
                }
              >
                ↻ Actualiser
              </button>
            </section>

            <div className="workspace">
              <main className="bomb-list">
                <DndContext
                  sensors={sensors}
                  collisionDetection={
                    closestCenter
                  }
                  onDragEnd={
                    handleDragEnd
                  }
                >
                  <SortableContext
                    items={filteredBombs.map(
                      (bomb) =>
                        bomb.id,
                    )}
                    strategy={
                      verticalListSortingStrategy
                    }
                  >
                    {filteredBombs.map(
                      (bomb) => (
                        <BombCard
                          key={bomb.id}
                          bombId={
                            bomb.id
                          }
                          number={
                            bombs.findIndex(
                              (
                                currentBomb,
                              ) =>
                                currentBomb.id ===
                                bomb.id,
                            ) + 1
                          }
                          title={
                            bomb.title
                          }
                          artist={
                            bomb.artist
                          }
                          year={
                            bomb.year
                          }
                          coverUrl={getCoverUrl(
                            bomb.cover,
                          )}
                          selected={
                            bomb.id ===
                            selectedBombId
                          }
                          canReorder={
                            canReorder
                          }
                          onSelect={() =>
                            setSelectedBombId(
                              bomb.id,
                            )
                          }
                        />
                      ),
                    )}
                  </SortableContext>
                </DndContext>

                {filteredBombs.length ===
                  0 && (
                  <section className="status-panel list-status">
                    Aucune Bomb ne
                    correspond à cette
                    recherche.
                  </section>
                )}
              </main>

              <aside className="editor-panel">
                {selectedBomb ? (
                  <>
                    <div className="editor-header">
                      <div>
                        <span className="editor-label">
                          Modification
                        </span>

                        <h2>
                          {selectedBomb.title ||
                            "Nouvelle Bomb"}
                        </h2>
                      </div>

                      <button
                        className="close-editor"
                        type="button"
                        onClick={() =>
                          setSelectedBombId(
                            null,
                          )
                        }
                        aria-label="Fermer le panneau"
                      >
                        ×
                      </button>
                    </div>

                    <div className="editor-cover">
                      {getCoverUrl(
                        selectedBomb.cover,
                      ) ? (
                        <img
                          src={getCoverUrl(
                            selectedBomb.cover,
                          )}
                          alt={`Pochette de ${selectedBomb.title}`}
                        />
                      ) : (
                        <span>💣</span>
                      )}
                    </div>

                    <div className="form-group">
                      <label htmlFor="artist">
                        Artiste
                      </label>

                      <input
                        id="artist"
                        type="text"
                        value={
                          selectedBomb.artist
                        }
                        onChange={(
                          event,
                        ) =>
                          updateSelectedBomb(
                            "artist",
                            event.target
                              .value,
                          )
                        }
                        placeholder="Nom de l’artiste"
                      />
                    </div>

                    <div className="form-group">
                      <label htmlFor="title">
                        Titre
                      </label>

                      <input
                        id="title"
                        type="text"
                        value={
                          selectedBomb.title
                        }
                        onChange={(
                          event,
                        ) =>
                          updateSelectedBomb(
                            "title",
                            event.target
                              .value,
                          )
                        }
                        placeholder="Titre de la Bomb"
                      />
                    </div>

                    <div className="form-group">
                      <label htmlFor="year">
                        Année
                      </label>

                      <input
                        id="year"
                        type="text"
                        inputMode="numeric"
                        value={
                          selectedBomb.year
                        }
                        onChange={(
                          event,
                        ) =>
                          updateSelectedBomb(
                            "year",
                            event.target
                              .value,
                          )
                        }
                      />
                    </div>

                    <div className="form-group">
                      <label htmlFor="spotify">
                        Lien Spotify
                      </label>

                      <input
                        id="spotify"
                        type="url"
                        value={
                          selectedBomb.spotify
                        }
                        onChange={(
                          event,
                        ) =>
                          updateSelectedBomb(
                            "spotify",
                            event.target
                              .value,
                          )
                        }
                        placeholder="https://open.spotify.com/..."
                      />
                    </div>

                    <div className="form-group">
                      <label htmlFor="deezer">
                        Lien Deezer
                      </label>

                      <input
                        id="deezer"
                        type="url"
                        value={
                          selectedBomb.deezer
                        }
                        onChange={(
                          event,
                        ) =>
                          updateSelectedBomb(
                            "deezer",
                            event.target
                              .value,
                          )
                        }
                        placeholder="https://www.deezer.com/..."
                      />
                    </div>

                    <div className="form-group">
                      <label htmlFor="appleMusic">
                        Lien Apple Music
                      </label>

                      <input
                        id="appleMusic"
                        type="url"
                        value={
                          selectedBomb.appleMusic
                        }
                        onChange={(
                          event,
                        ) =>
                          updateSelectedBomb(
                            "appleMusic",
                            event.target
                              .value,
                          )
                        }
                        placeholder="https://music.apple.com/..."
                      />
                    </div>

                    <div className="form-group">
                      <label htmlFor="previewUrl">
                        Lien de l’extrait
                        audio
                      </label>

                      <input
                        id="previewUrl"
                        type="url"
                        value={
                          selectedBomb.previewUrl
                        }
                        onChange={(
                          event,
                        ) =>
                          updateSelectedBomb(
                            "previewUrl",
                            event.target
                              .value,
                          )
                        }
                        placeholder="https://..."
                      />
                    </div>

                    <div className="form-group">
                      <label htmlFor="cover">
                        Chemin de la
                        pochette
                      </label>

                      <input
                        id="cover"
                        type="text"
                        value={
                          selectedBomb.cover
                        }
                        onChange={(
                          event,
                        ) =>
                          updateSelectedBomb(
                            "cover",
                            event.target
                              .value,
                          )
                        }
                        placeholder="assets/covers/..."
                      />
                    </div>

                    <div className="editor-actions">
                      <button
                        className="delete-button"
                        type="button"
                        onClick={
                          deleteSelectedBomb
                        }
                      >
                        Supprimer cette
                        Bomb
                      </button>
                    </div>

                    <div className="editor-notice active-notice">
                      <strong>
                        Enregistrer
                      </strong>{" "}
                      modifie uniquement
                      le fichier local.
                      <br />
                      <strong>
                        Publier
                      </strong>{" "}
                      envoie les
                      changements sur
                      GitHub puis
                      déclenche Netlify.
                    </div>
                  </>
                ) : (
                  <div className="editor-empty">
                    <div className="editor-empty-icon">
                      ✎
                    </div>

                    <h2>
                      Sélectionne une Bomb
                    </h2>

                    <p>
                      Clique sur une Bomb
                      pour afficher et
                      modifier ses
                      informations.
                    </p>
                  </div>
                )}
              </aside>
            </div>
          </>
        )}

      <ImportBombModal
        isOpen={importModalOpen}
        onClose={closeImportModal}
        onImport={
          handleImportedBomb
        }
      />
    </div>
  );
}

export default App;
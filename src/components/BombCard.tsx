import type { CSSProperties, KeyboardEvent } from "react";

import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";

type BombCardProps = {
  bombId: string;
  number: number;
  title: string;
  artist: string;
  year: string;
  coverUrl: string;
  selected: boolean;
  canReorder: boolean;
  onSelect: () => void;
};

export default function BombCard({
  bombId,
  number,
  title,
  artist,
  year,
  coverUrl,
  selected,
  canReorder,
  onSelect,
}: BombCardProps) {
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    transition,
    isDragging,
    isOver,
  } = useSortable({
    id: bombId,
    disabled: !canReorder,
  });

  function handleKeyDown(
    event: KeyboardEvent<HTMLElement>,
  ) {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      onSelect();
    }
  }

  const style: CSSProperties = {
    transform: CSS.Transform.toString(transform),
    transition,
  };

  const classNames = [
    "bomb-card",
    selected ? "selected" : "",
    isDragging ? "dragging" : "",
    isOver && !isDragging ? "drop-target" : "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <article
      ref={setNodeRef}
      style={style}
      className={classNames}
      role="button"
      tabIndex={0}
      onClick={onSelect}
      onKeyDown={handleKeyDown}
    >
      <button
        className={`drag-handle ${
          canReorder ? "enabled" : "disabled"
        }`}
        type="button"
        aria-label={`Déplacer ${title || "cette Bomb"}`}
        title={
          canReorder
            ? "Maintiens puis déplace cette Bomb"
            : "Efface la recherche pour réordonner"
        }
        onClick={(event) => {
          event.stopPropagation();
        }}
        {...attributes}
        {...listeners}
      >
        ☰
      </button>

      <div className="bomb-cover">
        {coverUrl ? (
          <img
            src={coverUrl}
            alt={`Pochette de ${title}`}
            draggable={false}
          />
        ) : (
          <span>💣</span>
        )}
      </div>

      <div className="bomb-infos">
        <div className="bomb-number">
          #{number.toString().padStart(3, "0")}
        </div>

        <h2>{title || "Titre non renseigné"}</h2>

        <p>{artist || "Artiste non renseigné"}</p>

        {year && (
          <span className="bomb-year">{year}</span>
        )}
      </div>

      <div className="card-arrow">›</div>
    </article>
  );
}
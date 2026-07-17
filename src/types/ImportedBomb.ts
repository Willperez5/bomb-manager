export type ImportedTrackLinks = {
  spotify: string;
  deezer: string;
  appleMusic: string;
};

export type ImportedBomb = {
  originalUrl: string;
  platform:
    | "spotify"
    | "deezer"
    | "appleMusic";

  artist: string;
  title: string;
  year: string;
  coverUrl: string;
  previewUrl: string;
  links: ImportedTrackLinks;
};
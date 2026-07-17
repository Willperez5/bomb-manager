export type MusicPlatform =
  | "spotify"
  | "deezer"
  | "appleMusic";

export type MusicPlatformDetails = {
  id: MusicPlatform;
  name: string;
};

const PLATFORM_DETAILS: Record<
  MusicPlatform,
  MusicPlatformDetails
> = {
  spotify: {
    id: "spotify",
    name: "Spotify",
  },

  deezer: {
    id: "deezer",
    name: "Deezer",
  },

  appleMusic: {
    id: "appleMusic",
    name: "Apple Music",
  },
};

function normalizeUrl(value: string) {
  const cleanValue = value.trim();

  if (
    cleanValue.startsWith("http://") ||
    cleanValue.startsWith("https://")
  ) {
    return cleanValue;
  }

  return `https://${cleanValue}`;
}

export function detectPlatform(
  value: string,
): MusicPlatformDetails | null {
  try {
    const url = new URL(normalizeUrl(value));

    const hostname = url.hostname
      .toLowerCase()
      .replace(/^www\./, "");

    if (
      hostname === "open.spotify.com" ||
      hostname.endsWith(".spotify.com") ||
      hostname === "spotify.link"
    ) {
      return PLATFORM_DETAILS.spotify;
    }

    if (
      hostname === "deezer.com" ||
      hostname.endsWith(".deezer.com") ||
      hostname === "deezer.page.link"
    ) {
      return PLATFORM_DETAILS.deezer;
    }

    if (
      hostname === "music.apple.com" ||
      hostname.endsWith(".music.apple.com") ||
      hostname === "apple.co"
    ) {
      return PLATFORM_DETAILS.appleMusic;
    }

    return null;
  } catch {
    return null;
  }
}
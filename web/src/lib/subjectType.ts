import { m } from '$lib/paraglide/messages.js';

export const labels = {
  movie: m.type_movie,
  'tv-show': m.type_tv_show,
  'tv-season': m.type_tv_season,
  'tv-episode': m.type_tv_episode,
  book: m.type_book,
  'book-series': m.type_book_series,
  webcomic: m.type_webcomic,
  album: m.type_album,
  'music-track': m.type_music_track,
  'music-artist': m.type_music_artist,
  'video-game': m.type_video_game,
  post: m.type_post,
  publication: m.type_publication,
  app: m.type_app,
  'web-page': m.type_web_page,
  'web-stream': m.type_web_stream,
  'code-repo': m.type_code_repo,
};

/** Types come from third-party records and the set is open, so an unknown one reads as itself. */
export function typeLabel(type: string): string {
  return Object.hasOwn(labels, type)
    ? labels[type as keyof typeof labels]()
    : type.replaceAll('-', ' ');
}

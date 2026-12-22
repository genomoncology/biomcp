// A page's browser title, which search results show. It is complete: no site name is added to it.
// It may differ from the visible heading, the front matter `title`.
export const TITLE_MAX = 60;
export const DESCRIPTION_MAX = 155;
export const browserTitle = (content) => [{ tag: 'title', content }];
export const browserTitleOf = (data) => data.head?.find((h) => h.tag === 'title')?.content;

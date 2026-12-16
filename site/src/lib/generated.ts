import { asset } from '$app/paths';

/** Address of a file that a workflow adds to `static/`: the generated types cannot know it. */
export const generated = (path: string): string => asset(path as Parameters<typeof asset>[0]);

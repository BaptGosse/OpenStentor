import type { GuideId } from '#lib/guides/types.ts';
import type { Notice } from '#lib/legal/types.ts';
import type { BrandCopy, Chrome, DownloadCopy, DownloadsPage, FeaturesCopy, GuidesBundle, HomeCopy, PageId } from '#lib/lang/types.ts';

declare global {
	namespace App {
		interface PageData {
			lang: string;
			chrome: Chrome;
			/** The pages that this language offers. */
			offered: Record<PageId, boolean>;
			/** The languages that have a home page. */
			live: string[];
			/** The language of the picture shown with a link, if one has been drawn. */
			social: string | null;
			/** Whether the fonts of this language have been made. */
			fonts: boolean;
			/** Address of the guide about Linux, in this language when it has the guides. */
			linux: string;
			/** Where `guide:<id>` links lead: the language of the guides that exist for this reader, and the slug of each. */
			guideLinks: { lang: string; slugs: Record<GuideId, string> };
			/** Address of the legal notice, when this language has it. */
			legal: string | null;
			/** The neutral address of the pages whose address has words of this language: the guides and the legal notice. */
			neutral: Record<string, string>;
			/** The same page in each language that offers it. */
			alternates?: Record<string, string>;
			/** The texts of the home page and of the download section, where a page has them. */
			copy?: HomeCopy;
			download?: DownloadCopy;
			/** The pictures of the home page, with their size. */
			stills?: Record<string, { width: number; height: number }>;
			downloads?: DownloadsPage;
			guides?: GuidesBundle;
			features?: FeaturesCopy;
			brand?: BrandCopy;
			/** The legal notice, on its own page. */
			notice?: Notice;
		}
	}
}

export {};

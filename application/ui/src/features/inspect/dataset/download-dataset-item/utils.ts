import { getApiUrl } from 'src/api/client';

import { downloadBlob } from '../../utils';

/**
 * Downloads a file from a URL by first fetching it as a Blob, then delegating
 * to `downloadBlob` for Tauri/browser-specific handling.
 */
export const downloadFile = async (url: string, name?: string): Promise<void> => {
    const fullUrl = getApiUrl(url);

    const response = await fetch(fullUrl);
    if (!response.ok) {
        throw new Error(`Failed to fetch file: ${response.statusText}`);
    }

    const blob = await response.blob();

    const contentDisposition = response.headers.get('Content-Disposition') ?? '';
    const filenameFromHeader = contentDisposition.match(/filename\*?=(?:UTF-8''|")?([^\";]+)/i)?.[1] ?? undefined;

    const filename = name ?? filenameFromHeader ?? fullUrl.split('/').pop() ?? 'download';

    await downloadBlob(blob, filename);
};

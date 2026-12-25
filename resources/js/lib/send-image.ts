import { csrfToken } from '@/lib/fetch-json';
import type { SavedImage } from '@/types';

/** An image that the server kept, or why it didn't, as a message for `t.message`. */
export type SentImage = { image: SavedImage } | { error: string };

/**
 * Sends one image for a gallery, before the form that saves it. It tells how much is sent, from 0 to 1, which `fetch`
 * can't. Aborting `signal` stops it, without an answer: the server deletes what no form saves.
 */
export function sendImage(file: File, onProgress: (sent: number) => void, signal: AbortSignal): Promise<SentImage> {
    return new Promise((resolve) => {
        const request = new XMLHttpRequest();
        const body = new FormData();
        body.append('image', file);

        request.open('POST', '/sent-images');
        request.setRequestHeader('Accept', 'application/json');
        request.setRequestHeader('X-XSRF-TOKEN', csrfToken());
        request.upload.addEventListener('progress', ({ loaded, total }) => onProgress(total > 0 ? loaded / total : 0));
        request.addEventListener('load', () => resolve(answerOf(request.status, request.responseText)));
        request.addEventListener('error', () => resolve({ error: 'errors.image_not_sent' }));
        signal.addEventListener('abort', () => request.abort(), { once: true });
        request.send(body);
    });
}

/** What the server answered. Anything but an image or a refusal, like a session that ended, only says that it failed. */
export function answerOf(status: number, text: string): SentImage {
    const failed = { error: 'errors.image_not_sent' };
    let answer: unknown;
    try {
        answer = JSON.parse(text);
    } catch {
        return failed;
    }
    if (typeof answer !== 'object' || answer === null) return failed;

    if (status === 200 && 'id' in answer) return { image: answer as SavedImage };
    if (status === 422 && 'errors' in answer) {
        const [message] = [(answer.errors as Record<string, string | string[]>).image].flat();

        return message ? { error: message } : failed;
    }

    return failed;
}

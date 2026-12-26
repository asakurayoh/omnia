/** The JSON of an address of the application, outside a visit. Throws when it answers an error. */
export async function fetchJson<T>(address: string, signal: AbortSignal): Promise<T> {
    const response = await fetch(address, { headers: { Accept: 'application/json' }, signal });
    if (!response.ok) throw new Error(`${address} didn’t load: ${response.status}`);

    return response.json();
}

/** Saves something beside the visits, even when the user leaves the page at once. */
export async function putJson(address: string, body: object): Promise<void> {
    await sendJson('PUT', address, body, { keepalive: true });
}

/** The JSON of an address that takes more than a query can hold. */
export async function postJson<T>(address: string, body: object, signal: AbortSignal): Promise<T> {
    const response = await sendJson('POST', address, body, { signal });

    return response.json();
}

/** What proves to the server that a request comes from its own pages. */
export function csrfToken(): string {
    return decodeURIComponent(document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/)?.[1] ?? '');
}

async function sendJson(method: string, address: string, body: object, options: RequestInit): Promise<Response> {
    const response = await fetch(address, {
        ...options,
        method,
        headers: {
            Accept: 'application/json',
            'Content-Type': 'application/json',
            'X-XSRF-TOKEN': csrfToken(),
        },
        body: JSON.stringify(body),
    });
    if (!response.ok) throw new Error(`${method} ${address} failed: ${response.status}`);

    return response;
}

/** The JSON of an address of the application, outside a visit. Throws when it answers an error. */
export async function fetchJson<T>(address: string, signal: AbortSignal): Promise<T> {
    const response = await fetch(address, { headers: { Accept: 'application/json' }, signal });
    if (!response.ok) throw new Error(`${address} didn’t load: ${response.status}`);

    return response.json();
}

/** Saves something beside the visits, even when the user leaves the page at once. */
export async function putJson(address: string, body: object): Promise<void> {
    const token = document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/)?.[1] ?? '';
    const response = await fetch(address, {
        method: 'PUT',
        headers: {
            Accept: 'application/json',
            'Content-Type': 'application/json',
            'X-XSRF-TOKEN': decodeURIComponent(token),
        },
        body: JSON.stringify(body),
        keepalive: true,
    });
    if (!response.ok) throw new Error(`${address} didn’t save: ${response.status}`);
}

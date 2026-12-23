/** The JSON of an address of the application, outside a visit. Throws when it answers an error. */
export async function fetchJson<T>(address: string, signal: AbortSignal): Promise<T> {
    const response = await fetch(address, { headers: { Accept: 'application/json' }, signal });
    if (!response.ok) throw new Error(`${address} didn’t load: ${response.status}`);

    return response.json();
}

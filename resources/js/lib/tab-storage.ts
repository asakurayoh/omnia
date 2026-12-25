/** Removes what the tab keeps under the keys that start with `prefix`, and says whether there was any. */
export function forgetKeys(prefix: string): boolean {
    const keys = Object.keys(window.sessionStorage).filter((key) => key.startsWith(prefix));
    for (const key of keys) window.sessionStorage.removeItem(key);

    return keys.length > 0;
}

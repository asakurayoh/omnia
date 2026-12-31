export interface Status {
    user: { name: string; superadmin: boolean } | null;
    space: string | null;
    role: 'manager' | 'member' | 'reader' | null;
    waitsForCode: boolean;
    users: { id: number; name: string; email: string }[];
    spaces: { name: string; address: string; state: 'open' | 'closed' }[];
}

export const levels = ['trace', 'debug', 'info', 'warning', 'error'] as const;

export type Level = (typeof levels)[number];

export interface LogEntry {
    time: string;
    level: Level;
    message: string;
    target: string;
    [detail: string]: unknown;
}

async function send(method: string, path: string, body?: object) {
    const response = await fetch(`/_dev/${path}`, {
        method,
        headers: { Accept: 'application/json', ...(body && { 'Content-Type': 'application/json' }) },
        body: body && JSON.stringify(body),
    });
    if (!response.ok) throw new Error(`${response.status} ${response.statusText}`);

    return response;
}

export async function loadStatus(): Promise<Status> {
    const response = await send('GET', `toolbar?${new URLSearchParams({ path: window.location.pathname })}`);

    return (await response.json()) as Status;
}

export async function loadLogs(level: Level, search: string): Promise<LogEntry[]> {
    const response = await send('GET', `logs?${new URLSearchParams({ level, search })}`);

    return (await response.json()) as LogEntry[];
}

/** A code that works, or `null` when no account has the address. */
export async function newSignInCode(): Promise<string | null> {
    const response = await send('POST', 'sign-in-code');

    return ((await response.json()) as { code: string | null }).code;
}

export const signInAs = (id: number) => send('POST', 'session', { user_id: id });
export const loadDemoData = () => send('POST', 'demo-data');
export const reset = () => send('DELETE', 'database');

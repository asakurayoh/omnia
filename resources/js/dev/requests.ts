import type { Role } from '@/lib/roles';

export interface Status {
    user: { name: string; superadmin: boolean } | null;
    space: string | null;
    role: Role | null;
    /** Whether the user visits the space as a superadmin. */
    visiting: boolean;
    installed: boolean;
    waitsForCode: boolean;
    /** Missing when it isn't on this computer: it can't be erased then. */
    database: string | null;
    users: { id: number; name: string; email: string }[];
    spaces: { id: string; name: string; address: string; state: 'open' | 'closed'; beingDeleted: boolean }[];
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

/** Browsers don't say where a request comes from over plain HTTP: Laravel then checks this token. */
function token() {
    const cookie = document.cookie.split('; ').find((cookie) => cookie.startsWith('XSRF-TOKEN='));

    return cookie && decodeURIComponent(cookie.slice('XSRF-TOKEN='.length));
}

async function send(method: string, path: string, body?: object) {
    const csrf = token();
    const response = await fetch(`/_dev/${path}`, {
        method,
        headers: {
            Accept: 'application/json',
            ...(csrf && { 'X-XSRF-TOKEN': csrf }),
            ...(body && { 'Content-Type': 'application/json' }),
        },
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

/** The token that the setup asks for. Replacing it makes the previous one useless. */
export async function setupToken(replace: boolean): Promise<string> {
    const response = await send(replace ? 'PUT' : 'POST', 'setup-token');

    return ((await response.json()) as { token: string }).token;
}

/** The latest link of this site received by email, or `null` when no recent email has one. */
export async function latestLink(): Promise<string | null> {
    const response = await send('GET', 'email-link');

    return ((await response.json()) as { url: string | null }).url;
}

/** Makes the latest invitation expire: gives its address, or `null` when none waits. */
export async function expireInvitation(): Promise<string | null> {
    const response = await send('DELETE', 'invitation');

    return ((await response.json()) as { email: string | null }).email;
}

/** Makes the 7 days of the latest request about a manager pass: gives their name, or `null` when none waits. */
export async function expireManagerRequest(): Promise<string | null> {
    const response = await send('DELETE', 'manager-request');

    return ((await response.json()) as { name: string | null }).name;
}

/** Makes the hour of the current user's visit pass. */
export const expireVisit = () => send('DELETE', 'visit');

/** Gives the current user another role in the space of the page. */
export const changeRole = (role: Role) =>
    send('PUT', 'role', { address: window.location.pathname.split('/')[1], role });

export const signInAs = (id: number) => send('POST', 'session', { user_id: id });
/** Make the 30 days of a space being deleted pass: its data is erased. */
export const eraseSpace = (id: string) => send('POST', 'space-erasure', { space_id: id });
export const loadDemoData = () => send('POST', 'demo-data');
export const reset = () => send('DELETE', 'database');

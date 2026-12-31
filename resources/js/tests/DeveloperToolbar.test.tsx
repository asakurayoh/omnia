// @vitest-environment jsdom
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';
import { DeveloperToolbar } from '../dev/developer-toolbar';

const status = {
    user: { name: 'Sam', superadmin: false },
    space: 'Famille',
    role: 'manager',
    visiting: false,
    installed: true,
    waitsForCode: true,
    database: 'db',
    users: [{ id: 7, name: 'Lou', email: 'lou@example.com' }],
    spaces: [
        { id: '1', name: 'Club', address: 'club', state: 'closed', beingDeleted: false },
        { id: '2', name: 'Voisins', address: 'voisins', state: 'open', beingDeleted: true },
    ],
};
const answers: Record<string, unknown> = {
    '/_dev/toolbar?path=%2F': status,
    '/_dev/setup-token': { token: 'abc123' },
    '/_dev/sign-in-code': { code: 'K7MXR4' },
    '/_dev/logs?level=info&search=': [
        { time: '2026-12-30T10:00:00Z', level: 'error', message: 'Broken', target: 'app' },
    ],
    '/_dev/logs?level=info&search=slow': [],
};
const request = vi.fn<typeof fetch>((path) =>
    Promise.resolve(new Response(JSON.stringify(answers[path as string] ?? {}))),
);

const webdriver = (value: boolean) => Object.defineProperty(navigator, 'webdriver', { value, configurable: true });

beforeEach(() => {
    vi.stubGlobal('fetch', request);
    webdriver(false);
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    request.mockClear();
    sessionStorage.clear();
    window.history.replaceState(null, '', '/');
});

const button = (name: string) => screen.findByRole('button', { name });
const sent = () => request.mock.calls.map(([path, options]) => `${options?.method} ${path as string}`);

async function open() {
    render(<DeveloperToolbar />);
    await userEvent.click(await button('Developer toolbar'));
    await screen.findByText('Famille');
}

test('the latest link opens, or the panel says that there is none', async () => {
    answers['/_dev/email-link'] = { url: null };
    await open();

    await userEvent.click(await button('Open the latest link received'));

    expect(await screen.findByText('No recent email has a link.')).toBeTruthy();
    expect(sent()).toContain('GET /_dev/email-link');

    answers['/_dev/email-link'] = { url: '#latest-link' };
    await userEvent.click(await button('Open the latest link received'));
    await waitFor(() => expect(window.location.hash).toBe('#latest-link'));
});

test('a visitor can make the hour of the visit pass', async () => {
    answers['/_dev/toolbar?path=%2F'] = { ...status, role: null, visiting: true };
    await open();
    expect(screen.getByText('Visitor')).toBeTruthy();

    await userEvent.click(await button('Make the hour of the visit pass'));

    expect(await screen.findByText(/^The hour passed/)).toBeTruthy();
    expect(sent()).toContain('DELETE /_dev/visit');
    answers['/_dev/toolbar?path=%2F'] = status;
});

test('the latest invitation expires, and the panel says which one', async () => {
    answers['/_dev/invitation'] = { email: 'kim@example.com' };
    await open();

    await userEvent.click(await button('Make the latest invitation expire'));

    expect(await screen.findByText('The invitation of kim@example.com expired')).toBeTruthy();
    expect(sent()).toContain('DELETE /_dev/invitation');

    answers['/_dev/invitation'] = { email: null };
    await userEvent.click(await button('Make the latest invitation expire'));
    expect(await screen.findByText('No invitation waits.')).toBeTruthy();
});

test('the panel shows the status and the shortcuts', async () => {
    await open();

    expect(screen.getAllByRole('definition').map((fact) => fact.textContent)).toEqual([
        'Famille',
        'Sam',
        'Manager',
        'English',
    ]);
    expect(screen.getByRole('link', { name: 'Club (closed)' }).getAttribute('href')).toBe('/club');
    expect(screen.getByRole('link', { name: 'Mailpit' }).getAttribute('href')).toMatch(/:8026$/);

    await userEvent.click(await button('Get the sign-in code'));
    expect(await screen.findByText('K7MXR4')).toBeTruthy();
});

test('the status follows the page', async () => {
    await open();
    request.mockResolvedValueOnce(new Response(JSON.stringify({ ...status, space: 'Club' })));
    document.dispatchEvent(new CustomEvent('inertia:navigate'));

    expect(await screen.findByText('Club')).toBeTruthy();
});

test('signing in as someone sends their ID', async () => {
    await open();
    await userEvent.click(await button('Lou'));

    await waitFor(() => expect(sent()).toContain('POST /_dev/session'));
    expect(request.mock.lastCall?.[1]?.body).toBe('{"user_id":7}');
});

test('the role can change in the space of the page', async () => {
    window.history.replaceState(null, '', '/famille/membres');
    answers['/_dev/toolbar?path=%2Ffamille%2Fmembres'] = status;
    await open();
    expect((await button('Manager')).getAttribute('aria-pressed')).toBe('true');

    await userEvent.click(await button('Reader'));

    await waitFor(() => expect(sent()).toContain('PUT /_dev/role'));
    const call = request.mock.calls.find(([path]) => path === '/_dev/role');
    expect(call?.[1]?.body).toBe('{"address":"famille","role":"reader"}');
});

test('nobody changes a role that they do not have', async () => {
    request.mockResolvedValueOnce(new Response(JSON.stringify({ ...status, role: null })));
    await open();

    expect(screen.queryByRole('button', { name: 'Reader' })).toBeNull();
});

test('the 30 days of a space being deleted can pass', async () => {
    await open();
    expect(screen.queryByRole('link', { name: /Voisins/ })).toBeNull();
    expect(screen.queryByRole('button', { name: /Club/ })).toBeNull();

    await userEvent.click(await button('Make the 30 days pass: Voisins'));

    await waitFor(() => expect(sent()).toContain('POST /_dev/space-erasure'));
    const call = request.mock.calls.find(([path]) => path === '/_dev/space-erasure');
    expect(call?.[1]?.body).toBe('{"space_id":"2"}');
});

test.each([
    ['Demo data', 'POST /_dev/demo-data'],
    ['Reset', 'DELETE /_dev/database'],
])('%s asks for a confirmation', async (name, call) => {
    await open();
    await userEvent.click(await button(name));
    expect(screen.getByText(/erases the whole local database, “db”/)).toBeTruthy();
    expect(document.activeElement?.textContent).toBe('Cancel');
    expect(sent()).not.toContain(call);

    await userEvent.click(await button('Erase everything'));
    await waitFor(() => expect(sent()).toContain(call));
});

test('the logs can be searched', async () => {
    await open();
    await userEvent.click(await button('Logs'));
    expect(await screen.findByText(/Broken/)).toBeTruthy();

    await userEvent.type(screen.getByLabelText('Search'), 'slow');
    expect(await screen.findByText('Nothing matches.')).toBeTruthy();
});

test('a failure is shown', async () => {
    await open();
    request.mockResolvedValueOnce(new Response(null, { status: 500, statusText: 'Broken' }));
    await userEvent.click(await button('Lou'));

    expect((await screen.findByRole('alert')).textContent).toContain('500');
});

test('it stays hidden for the session, until the keyboard shortcut', async () => {
    await open();
    await userEvent.click(await button('Hide'));
    expect(screen.queryByRole('button')).toBeNull();

    cleanup();
    render(<DeveloperToolbar />);
    expect(screen.queryByRole('button')).toBeNull();

    await userEvent.keyboard('{Alt>}{Shift>}{d}{/Shift}{/Alt}');
    expect(await button('Developer toolbar')).toBeTruthy();
});

test('a browser driven by a test shows it only when asked', async () => {
    webdriver(true);
    render(<DeveloperToolbar />);
    expect(screen.queryByRole('button')).toBeNull();

    cleanup();
    window.history.replaceState(null, '', '/?developer-toolbar');
    render(<DeveloperToolbar />);
    expect(await button('Developer toolbar')).toBeTruthy();
});

test('a database on another computer cannot be erased', async () => {
    request.mockResolvedValueOnce(new Response(JSON.stringify({ ...status, database: null })));
    await open();
    await userEvent.click(await button('Reset'));

    expect((await button('Erase everything')).hasAttribute('disabled')).toBe(true);
    expect(screen.getByText(/isn't on this computer/)).toBeTruthy();
});

test('a status that fails to load says so before anything is erased', async () => {
    request.mockResolvedValueOnce(new Response(null, { status: 500, statusText: 'Broken' }));
    render(<DeveloperToolbar />);
    await userEvent.click(await button('Developer toolbar'));
    await userEvent.click(await button('Reset'));

    expect(screen.getByRole('alert').textContent).toContain('500');
    expect(screen.queryByText(/isn't on this computer/)).toBeNull();
    expect((await button('Erase everything')).hasAttribute('disabled')).toBe(true);
});

test('until the setup is done, its token can be shown, copied and replaced', async () => {
    const writeText = vi.fn(() => Promise.resolve());
    Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true });
    await open();
    expect(screen.queryByRole('button', { name: 'Get the setup token' })).toBeNull();
    cleanup();

    request.mockResolvedValueOnce(new Response(JSON.stringify({ ...status, installed: false, waitsForCode: false })));
    await open();
    await userEvent.click(await button('Get the setup token'));
    expect(await screen.findByText('abc123')).toBeTruthy();
    expect(sent()).toContain('POST /_dev/setup-token');

    await userEvent.click(await button('Copy'));
    expect(writeText).toHaveBeenCalledWith('abc123');
    expect(await screen.findByText('The token was copied.')).toBeTruthy();

    await userEvent.click(await button('Replace the token'));
    await waitFor(() => expect(sent()).toContain('PUT /_dev/setup-token'));
});

test('a shortcut keeps the focus while it waits, and runs once', async () => {
    await open();
    const code = await button('Get the sign-in code');
    let answer: (response: Response) => void = () => {};
    request.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
    request.mockClear();

    await userEvent.click(code);
    await userEvent.keyboard('{Enter}');
    expect(document.activeElement).toBe(code);
    expect(sent()).toEqual(['POST /_dev/sign-in-code']);

    answer(new Response(JSON.stringify({ code: 'K7MXR4' })));
    expect(await screen.findByText('K7MXR4')).toBeTruthy();
    expect(document.activeElement).toBe(code);
});

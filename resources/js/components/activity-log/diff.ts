/** A piece of a value that changed: `same` and `added` make up the new value, `removed` was only in the old one. */
export type Part = { type: 'same' | 'removed' | 'added'; text: string };

/** The most pairs of words compared, once the start and the end that didn't change are set aside: about 250 by 250. */
const maxComparisons = 250_000;

/** Fewer unchanged letters than this between two changes make one change: “a planet” → “Arrakis, a world”. */
const minUnchanged = 4;

/** Under this share of the shorter text left unchanged, it was rewritten. */
const rewritten = 0.3;

/** Words, spaces and punctuation, each on its own. */
const tokenPattern = /\s+|[\p{L}\p{M}\p{N}]+(?:['’.-][\p{L}\p{M}\p{N}]+)*|[^\s\p{L}\p{M}\p{N}]+/gu;

/** What changed between two unchanged texts, the one after it included. */
type Hunk = { removed: string; added: string; same: string };

/** The whole old value, then the whole new one; an empty one is left out. */
export function replaced(before: string, after: string): Part[] {
    const parts: Part[] = [
        { type: 'removed', text: before },
        { type: 'added', text: after },
    ];

    return parts.filter(({ text }) => text !== '');
}

/** The new text with only the words that changed marked, or both texts whole when almost all of it was rewritten. */
export function diffText(before: string, after: string): Part[] {
    const { start, hunks } = compare(before.match(tokenPattern) ?? [], after.match(tokenPattern) ?? []);
    const merged: Hunk[] = [];
    for (const hunk of hunks) {
        const last = merged.at(-1);
        if (last && letters(last.same) < minUnchanged) {
            last.removed += last.same + hunk.removed;
            last.added += last.same + hunk.added;
            last.same = hunk.same;
        } else {
            merged.push({ ...hunk });
        }
    }

    const unchanged = letters(start) + merged.reduce((sum, { same }) => sum + letters(same), 0);
    if (unchanged < rewritten * Math.min(letters(before), letters(after))) return replaced(before, after);

    const parts: Part[] = [];
    const push = (type: Part['type'], text: string) => {
        const last = parts.at(-1);
        if (last?.type === type) last.text += text;
        else if (text) parts.push({ type, text });
    };
    push('same', start);
    for (const { removed, added, same } of merged) {
        // The spaces around a change aren't part of it, so that only words are colored.
        const [oldText, newText] = [removed.trim(), added.trim()];
        push('same', leadingSpace(added) || leadingSpace(removed));
        push('removed', oldText);
        if (oldText && newText) push('same', ' ');
        push('added', newText);
        if (newText || oldText) push('same', trailingSpace(added) || trailingSpace(removed));
        push('same', same);
    }

    return parts.some(({ type }) => type !== 'same') ? parts : replaced(before, after);
}

/** An entity as a value shows it: its title, with the values associated with it. */
export type NamedEntity = { id: string; text: string };

/**
 * The new list, separated by commas, with only the entities added, removed or shown otherwise marked; each one removed
 * is where it was. Both lists whole when they have nothing in common.
 */
export function diffEntities(before: NamedEntity[], after: NamedEntity[]): Part[] {
    const old = new Map(before.map(({ id, text }) => [id, text]));
    const kept = new Set(after.map(({ id }) => id));
    if (!after.some(({ id, text }) => old.get(id) === text)) return replaced(textOf(before), textOf(after));

    const groups: Part[][] = [];
    const gone = before.map(({ id, text }) => ({ id, text, isKept: kept.has(id) }));
    const pushGoneBefore = (id?: string) => {
        const end = id === undefined ? gone.length : gone.findIndex((entity) => entity.id === id);
        for (const { text, isKept } of gone.splice(0, Math.max(end, 0))) {
            if (!isKept) groups.push([{ type: 'removed', text }]);
        }
    };
    for (const { id, text } of after) {
        const oldText = old.get(id);
        if (oldText !== undefined) pushGoneBefore(id);
        if (oldText === text) groups.push([{ type: 'same', text }]);
        else if (oldText === undefined) groups.push([{ type: 'added', text }]);
        else
            groups.push([
                { type: 'removed', text: oldText },
                { type: 'same', text: ' ' },
                { type: 'added', text },
            ]);
    }
    pushGoneBefore();

    return groups.flatMap((group, index): Part[] => (index > 0 ? [{ type: 'same', text: ', ' }, ...group] : group));
}

function textOf(entities: NamedEntity[]): string {
    return entities.map(({ text }) => text).join(', ');
}

function letters(text: string): number {
    return text.replace(/\s/g, '').length;
}

function leadingSpace(text: string): string {
    return text.slice(0, text.length - text.trimStart().length);
}

function trailingSpace(text: string): string {
    return text.slice(text.trimEnd().length);
}

/** The unchanged start, then each change with what follows it, from the longest common sequence of tokens. */
function compare(before: string[], after: string[]): { start: string; hunks: Hunk[] } {
    const shortest = Math.min(before.length, after.length);
    let start = 0;
    while (start < shortest && before[start] === after[start]) start++;
    let end = 0;
    while (end < shortest - start && before[before.length - 1 - end] === after[after.length - 1 - end]) end++;

    const a = before.slice(start, before.length - end);
    const b = after.slice(start, after.length - end);
    const suffix = before.slice(before.length - end).join('');
    const hunks: Hunk[] = [];
    if (a.length * b.length > maxComparisons) {
        hunks.push({ removed: a.join(''), added: b.join(''), same: '' });
    } else {
        const common = commonLengths(a, b);
        const change = () => {
            if (hunks.length === 0 || hunks[hunks.length - 1].same) hunks.push({ removed: '', added: '', same: '' });

            return hunks[hunks.length - 1];
        };
        let [i, j] = [0, 0];
        while (i < a.length || j < b.length) {
            if (i < a.length && j < b.length && a[i] === b[j]) {
                hunks[hunks.length - 1].same += a[i++];
                j++;
            } else if (j === b.length || (i < a.length && common(i + 1, j) >= common(i, j + 1))) {
                change().removed += a[i++];
            } else {
                change().added += b[j++];
            }
        }
    }
    if (hunks.length > 0) hunks[hunks.length - 1].same += suffix;

    return { start: before.slice(0, start).join('') + (hunks.length === 0 ? suffix : ''), hunks };
}

/** How many tokens the rest of `a` from `i` and the rest of `b` from `j` have in common, in order. */
function commonLengths(a: string[], b: string[]): (i: number, j: number) => number {
    const width = b.length + 1;
    const lengths = new Uint32Array((a.length + 1) * width);
    for (let i = a.length - 1; i >= 0; i--) {
        for (let j = b.length - 1; j >= 0; j--) {
            lengths[i * width + j] =
                a[i] === b[j]
                    ? lengths[(i + 1) * width + j + 1] + 1
                    : Math.max(lengths[(i + 1) * width + j], lengths[i * width + j + 1]);
        }
    }

    return (i, j) => lengths[i * width + j];
}

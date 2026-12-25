import {
    ArrowUpDownIcon,
    BotIcon,
    GitMergeIcon,
    HistoryIcon,
    KeyRoundIcon,
    LogOutIcon,
    type LucideIcon,
    MailIcon,
    PencilIcon,
    PlusIcon,
    Trash2Icon,
} from 'lucide-react';

import type { TranslationKey } from '@/lib/i18n';
import type { ActivityAction } from '@/types';

export type Action = ActivityAction;

/** The events that aren't `other`. The server filters by action the same way, in `src/models/activity_filters.rs`. */
export const eventActions: Record<string, Action> = {
    created: 'added',
    shared_property_added: 'added',
    updated: 'edited',
    deleted: 'deleted',
    shared_property_removed: 'deleted',
};

export function actionOf(event: string | null): Action {
    return eventActions[event ?? ''] ?? 'other';
}

/** The background and the text of an action, with a contrast of at least 4.5:1 in both themes. */
export const actionColors: Record<Action, string> = {
    added: 'bg-green-100 text-green-800 dark:bg-green-950 dark:text-green-300',
    edited: 'bg-blue-100 text-blue-800 dark:bg-blue-950 dark:text-blue-300',
    deleted: 'bg-red-100 text-red-800 dark:bg-red-950 dark:text-red-300',
    other: 'bg-muted text-foreground/70',
};

const actionIcons: Record<Action, LucideIcon> = {
    added: PlusIcon,
    edited: PencilIcon,
    deleted: Trash2Icon,
    other: HistoryIcon,
};

/** The other events with an icon of their own. */
const eventIcons: Record<string, LucideIcon> = {
    signed_in: KeyRoundIcon,
    signed_out: LogOutIcon,
    merged: GitMergeIcon,
    reordered: ArrowUpDownIcon,
    properties_reordered: ArrowUpDownIcon,
    email_change_requested: MailIcon,
    email_change_cancelled: MailIcon,
    email_change_confirmed: MailIcon,
    email_change_reverted: MailIcon,
    email_replaced: MailIcon,
    assistant_connected: BotIcon,
    assistant_disconnected: BotIcon,
};

export function iconOf(event: string | null): LucideIcon {
    return eventIcons[event ?? ''] ?? actionIcons[actionOf(event)];
}

/** What can happen to the image of an item or an entity. */
export const imageEvents = {
    added: { action: 'added', label: 'activity.image_added' },
    replaced: { action: 'edited', label: 'activity.image_replaced' },
    removed: { action: 'deleted', label: 'activity.image_removed' },
} as const satisfies Record<string, { action: Action; label: TranslationKey }>;

export type ImageEvent = keyof typeof imageEvents;

export function isImageEvent(event: unknown): event is ImageEvent {
    return typeof event === 'string' && event in imageEvents;
}

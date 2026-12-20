import type { Locale } from '@/lib/i18n';

/** The permission names in `src/models/permissions.rs`. */
export type Permission = 'manage settings' | 'manage item types';

export type User = {
    id: number;
    name: string;
    email: string;
    permissions: Permission[];
};

export type DevToolbarUser = Pick<User, 'id' | 'name' | 'email'>;

/** Only in the local environment; `null` elsewhere. `users` lists whom to sign in as, for guests only. */
export type DevToolbar = {
    installed: boolean;
    google: boolean;
    loginEmail: string | null;
    users: DevToolbarUser[];
};

export type SharedProps = {
    appName: string;
    locale: Locale;
    auth: { user: User | null };
    status: string | null;
    devToolbar: DevToolbar | null;
};

export type Gender = 'masculine' | 'feminine';

export type PropertyKind = 'text' | 'long_text' | 'number' | 'boolean';

export type Property = {
    id: string;
    label: string;
    slug: string;
    kind: PropertyKind;
    required: boolean;
};

/** A property in a form: `id` is missing until it is saved, and `key` tells the rows apart. */
export type PropertyDraft = Omit<Property, 'id'> & { id?: string; key: string };

/** What step 1 of the item type wizard defines. */
export type ItemTypeName = {
    singular: string;
    plural: string;
    gender: Gender;
    slug: string;
};

export type ItemType = ItemTypeName & {
    id: string;
    properties: Property[];
};

import { DevToolbarLayout } from '@/layouts/dev-toolbar-layout';
import AppLayout from '@/layouts/app-layout';
import { GuestLayout } from '@/layouts/auth-layout';
import type { SharedProps } from '@/types';

/**
 * The `layout` of every page with the application's header: `Collection.layout = appLayout`. Inertia keeps the same
 * header mounted between these pages, so its menus finish closing over the next one. A page's own layout replaces the
 * default one, so `DevToolbarLayout` comes first here.
 */
export const appLayout = [DevToolbarLayout, AppLayout];

/** The help reads signed in or not: in the application for users, in the sign-in pages' frame for visitors. */
export const helpLayout = ({ auth }: SharedProps) => (auth.user ? appLayout : [DevToolbarLayout, GuestLayout]);

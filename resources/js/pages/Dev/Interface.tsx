import { Link } from '@inertiajs/react';
import {
    BookIcon,
    CircleHelpIcon,
    DiscIcon,
    EllipsisIcon,
    FilmIcon,
    LayoutGridIcon,
    PlusIcon,
    UserIcon,
    UsersIcon,
} from 'lucide-react';
import { type ReactElement, type ReactNode, useState } from 'react';
import { toast } from 'sonner';

import type { MenuSection } from '@/components/navigation';
import { PageHeader } from '@/components/page-header';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Dialog, DialogClose, DialogContent, DialogFooter, DialogTrigger } from '@/components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { SortableTable } from '@/components/ui/sortable-table';
import { Actions, Table } from '@/components/ui/table';
import { Textarea } from '@/components/ui/textarea';
import { type Locale, useTranslate } from '@/i18n';
import { AppLayout } from '@/layouts/app-layout';

interface Props {
    locale: Locale;
    page: 'components' | 'members';
}

function address(locale: Locale, page: Props['page'], anchor = '') {
    return `/_dev/interface${page === 'members' ? '/members' : ''}?locale=${locale}${anchor}`;
}

export default function Interface({ locale, page }: Props) {
    return (
        <div className="flex flex-col gap-8">
            {page === 'members' ? <Members /> : <Components />}
            <Languages locale={locale} page={page} />
        </div>
    );
}

Interface.layout = (page: ReactElement<Props>) => <SampleLayout {...page.props}>{page}</SampleLayout>;

function SampleLayout({ locale, page, children }: Props & { children: ReactNode }) {
    const t = useTranslate();
    const sample = (name: string) => address(locale, 'components', `#${name}`);

    const menu: MenuSection[] = [
        {
            links: [
                {
                    label: t('Components'),
                    href: address(locale, 'components'),
                    icon: LayoutGridIcon,
                    current: page === 'components',
                },
                {
                    label: t('Members'),
                    href: address(locale, 'members'),
                    icon: UsersIcon,
                    count: 3,
                    current: page === 'members',
                },
            ],
        },
        ...[t('Home'), t('The family cottage by the lake, with everything that stayed in the attic')].map(
            (title, index) => ({
                title,
                links: [
                    {
                        label: t('Books'),
                        href: sample(`books-${index}`),
                        icon: BookIcon,
                        count: 1204,
                        children: [
                            { label: t('To read'), href: sample(`to-read-${index}`), count: 6 },
                            { label: t('On loan'), href: sample(`on-loan-${index}`), count: 2 },
                        ],
                    },
                    { label: t('Records'), href: sample(`records-${index}`), icon: DiscIcon, count: 10 },
                    { label: t('Movies'), href: sample(`movies-${index}`), icon: FilmIcon, count: 16 },
                ],
            }),
        ),
        { links: [{ label: t('Authors'), href: sample('authors'), icon: UserIcon, count: 31 }] },
    ];
    const account = {
        name: 'Ann Roy',
        links: [
            { label: t('My profile'), href: sample('profile'), icon: UserIcon },
            { label: t('Help'), href: sample('help'), icon: CircleHelpIcon },
        ],
    };

    return (
        <AppLayout menu={menu} account={account}>
            {children}
        </AppLayout>
    );
}

function Components() {
    const t = useTranslate();
    const addBook = () => toast(t('The book was added.'));

    return (
        <>
            <PageHeader
                eyebrow="Interface"
                title={t('Components')}
                count={8}
                action={
                    <Button onClick={addBook}>
                        <PlusIcon aria-hidden="true" />
                        {t('Add')}
                    </Button>
                }
            />

            <Sample title={t('Buttons')}>
                <Button>{t('Save')}</Button>
                <Button variant="outline">{t('Cancel')}</Button>
                <Button variant="ghost">{t('Help')}</Button>
                <Button variant="destructive">{t('Remove')}</Button>
                <Button disabled>{t('Unavailable')}</Button>
            </Sample>

            <Sample title={t('Fields')}>
                <div className="flex w-full max-w-sm flex-col gap-4">
                    <Field label={t('Name')}>{(control) => <Input {...control} placeholder="Ann Roy" />}</Field>
                    <Field label={t('Email')} help={t('We never share it.')} error={t('This address is not valid.')}>
                        {(control) => <Input {...control} type="email" defaultValue="ann@" />}
                    </Field>
                    <Field label={t('Help text')}>{(control) => <Textarea {...control} />}</Field>
                    <Checkbox label={t('Several values')} />
                </div>
            </Sample>

            <Sample title={t('Dialog')}>
                <Dialog>
                    <DialogTrigger asChild>
                        <Button variant="outline">{t('Open the dialog')}</Button>
                    </DialogTrigger>
                    <DialogContent title={t('Remove this book?')} description={t('This cannot be undone.')}>
                        <DialogFooter>
                            <DialogClose asChild>
                                <Button variant="outline">{t('Cancel')}</Button>
                            </DialogClose>
                            <DialogClose asChild>
                                <Button variant="destructive">{t('Remove')}</Button>
                            </DialogClose>
                        </DialogFooter>
                    </DialogContent>
                </Dialog>
            </Sample>

            <Sample title={t('Menu')}>
                <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                        <Button variant="outline" size="icon" aria-label={t('Actions')}>
                            <EllipsisIcon />
                        </Button>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="start">
                        <DropdownMenuItem onSelect={addBook}>
                            <PlusIcon aria-hidden="true" />
                            {t('Add')}
                        </DropdownMenuItem>
                        <DropdownMenuItem disabled>{t('Unavailable')}</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </Sample>

            <Sample title={t('Table')}>
                <Table
                    label={t('Books')}
                    columns={[t('Title'), t('Author'), t('Status')]}
                    rows={[
                        { key: 1, cells: ['Dune', 'Frank Herbert', <Badge>{t('Read')}</Badge>] },
                        { key: 2, cells: ["Bonheur d'occasion", 'Gabrielle Roy', <Badge>{t('To read')}</Badge>] },
                    ]}
                />
                <Table
                    label={t('Members')}
                    columns={[t('Name'), t('Actions')]}
                    rows={[
                        {
                            key: 1,
                            cells: [
                                'Ann Roy',
                                <Actions>
                                    <Button variant="outline">{t('Change the role')}</Button>
                                    <Button variant="outline">{t('Remove')}</Button>
                                </Actions>,
                            ],
                        },
                        {
                            key: 2,
                            cells: [
                                'Sam Côté',
                                <Actions>
                                    <Button variant="outline">{t('Ask for a change')}</Button>
                                </Actions>,
                            ],
                        },
                    ]}
                />
            </Sample>

            <Sample title={t('Order')}>
                <SortableSample />
            </Sample>

            <Sample title={t('Badges')}>
                <Badge>24</Badge>
                <Badge>{t('To read')}</Badge>
            </Sample>

            <Sample title={t('Messages')}>
                <Button variant="outline" onClick={addBook}>
                    {t('Show a message')}
                </Button>
            </Sample>
        </>
    );
}

function SortableSample() {
    const t = useTranslate();
    const [names, setNames] = useState(['Dune', "Bonheur d'occasion", 'Kamouraska']);

    return (
        <SortableTable
            label={t('Books')}
            columns={[t('Title')]}
            rows={names.map((name) => ({ key: name, name, cells: [name] }))}
            onReorder={setNames}
        />
    );
}

function Members() {
    const t = useTranslate();

    return (
        <>
            <PageHeader eyebrow="Interface" title={t('Members')} count={3} />
            <Table
                label={t('Members')}
                columns={[t('Name'), t('Email')]}
                rows={[
                    { key: 1, cells: ['Ann Roy', 'ann@example.com'] },
                    { key: 2, cells: ['Sam Côté', 'sam@example.com'] },
                    {
                        key: 3,
                        cells: [
                            'Marie-Philippe-Alexandrine de la Bruère-Montarville',
                            'marie-philippe-alexandrine.de-la-bruere-montarville@example.com',
                        ],
                    },
                ]}
            />
        </>
    );
}

function Sample({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="flex flex-col gap-3">
            <h2 className="text-lg font-semibold">{title}</h2>
            <div className="flex flex-wrap items-center gap-2">{children}</div>
        </section>
    );
}

function Languages({ locale, page }: Props) {
    const names = { en: 'English', fr: 'Français' } as const;

    return (
        <div className="flex gap-2 border-t pt-4">
            {(['en', 'fr'] as const).map((code) => (
                <Button key={code} asChild variant={code === locale ? 'primary' : 'outline'}>
                    <Link
                        href={address(code, page)}
                        preserveState
                        lang={code}
                        aria-current={code === locale ? 'true' : undefined}
                    >
                        {names[code]}
                    </Link>
                </Button>
            ))}
        </div>
    );
}

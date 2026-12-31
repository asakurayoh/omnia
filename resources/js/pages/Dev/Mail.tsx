import { Head, Link } from '@inertiajs/react';

interface Choices {
    email: string;
    locale: 'en' | 'fr';
    format: 'html' | 'text';
    width: 'desktop' | 'phone';
}

interface Props {
    previews: readonly { key: string; name: string }[];
    selected: Choices;
    email: {
        subject: string;
        html: string | null;
        text: string | null;
    };
}

const options = [
    { choice: 'locale', label: 'Language', values: { en: 'English', fr: 'French' } },
    { choice: 'format', label: 'Format', values: { html: 'HTML', text: 'Text' } },
    { choice: 'width', label: 'Width', values: { desktop: 'Desktop', phone: 'Phone' } },
] as const;

export default function Mail({ previews, selected, email }: Props) {
    return (
        <>
            <Head title="Emails" />

            <div className="flex min-h-screen flex-col bg-zinc-100 text-sm text-zinc-900 md:flex-row">
                <nav
                    aria-label="Emails"
                    className="shrink-0 border-zinc-200 bg-white p-4 max-md:border-b md:w-56 md:border-r"
                >
                    <h1 className="mb-3 px-3 font-semibold">Emails</h1>
                    <ul className="flex flex-col gap-1">
                        {previews.map(({ key, name }) => (
                            <li key={key}>
                                <ChoiceLink selected={selected} change={{ email: key }} className="block">
                                    {name}
                                </ChoiceLink>
                            </li>
                        ))}
                    </ul>
                </nav>

                <main className="flex min-w-0 grow flex-col gap-4 p-4">
                    <div className="flex flex-wrap gap-4">
                        {options.map(({ choice, label, values }) => (
                            <div key={choice} role="group" aria-label={label} className="flex rounded-md bg-white p-1">
                                {Object.entries(values).map(([value, name]) => (
                                    <ChoiceLink key={value} selected={selected} change={{ [choice]: value }}>
                                        {name}
                                    </ChoiceLink>
                                ))}
                            </div>
                        ))}
                    </div>

                    <p>
                        <span className="text-zinc-600">Subject:</span>{' '}
                        <span lang={selected.locale}>{email.subject}</span>
                    </p>

                    <div
                        className={`flex w-full grow flex-col bg-white shadow-sm ${selected.width === 'phone' ? 'max-w-[375px]' : ''}`}
                    >
                        <Body selected={selected} html={email.html} text={email.text} />
                    </div>
                </main>
            </div>
        </>
    );
}

function Body({ selected, html, text }: { selected: Choices; html: string | null; text: string | null }) {
    if (selected.format === 'text') {
        return text === null ? (
            <p className="p-4">This email has no text version.</p>
        ) : (
            <pre lang={selected.locale} className="p-4 wrap-anywhere whitespace-pre-wrap">
                {text}
            </pre>
        );
    }

    return html === null ? (
        <p className="p-4">This email has no HTML version.</p>
    ) : (
        <iframe title="Email" sandbox="" srcDoc={html} className="min-h-[600px] w-full grow" />
    );
}

interface ChoiceLinkProps {
    selected: Choices;
    change: Partial<Choices>;
    className?: string;
    children: string;
}

function ChoiceLink({ selected, change, className = '', children }: ChoiceLinkProps) {
    const target = { ...selected, ...change };
    const { email, locale, format, width } = target;
    const current = Object.entries(change).every(([choice, value]) => selected[choice as keyof Choices] === value);

    return (
        <Link
            href={`/_dev/mail?${new URLSearchParams({ email, locale, format, width }).toString()}`}
            aria-current={current ? 'true' : undefined}
            className={`rounded px-3 py-1 hover:bg-zinc-100 aria-[current]:bg-zinc-900 aria-[current]:text-white ${className}`}
        >
            {children}
        </Link>
    );
}

import { useEffect, useState } from 'react';

import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Failure } from '@/dev/failure';
import { type Level, levels, loadLogs, type LogEntry } from '@/dev/requests';
import { useDocumentTranslate } from '@/dev/translate';

export function Logs({ onBack }: { onBack: () => void }) {
    const t = useDocumentTranslate();
    const [level, setLevel] = useState<Level>('info');
    const [search, setSearch] = useState('');
    const [refresh, setRefresh] = useState(0);
    const [entries, setEntries] = useState<LogEntry[]>();
    const [failure, setFailure] = useState<string>();

    useEffect(() => {
        let isLatest = true;
        // Once people stop typing.
        const timer = window.setTimeout(() => {
            loadLogs(level, search).then(
                (entries) => {
                    if (!isLatest) return;
                    setEntries(entries);
                    setFailure(undefined);
                },
                (error: unknown) => isLatest && setFailure(String(error)),
            );
        }, 200);

        return () => {
            isLatest = false;
            window.clearTimeout(timer);
        };
    }, [level, search, refresh]);

    return (
        <>
            <div className="flex flex-wrap items-center justify-between gap-2">
                <h2 className="text-lg font-semibold">{t('Logs')}</h2>
                <div className="flex gap-2">
                    <Button variant="outline" onClick={() => setRefresh(refresh + 1)}>
                        {t('Refresh')}
                    </Button>
                    <Button variant="outline" autoFocus onClick={onBack}>
                        {t('Back')}
                    </Button>
                </div>
            </div>
            <Field label={t('Lowest level')}>
                {(control) => (
                    <select
                        {...control}
                        value={level}
                        onChange={({ target }) => setLevel(target.value as Level)}
                        className="min-h-11 rounded-md border border-input bg-card px-3 text-base lg:min-h-9 lg:text-sm"
                    >
                        {levels.map((level) => (
                            <option key={level}>{level}</option>
                        ))}
                    </select>
                )}
            </Field>
            <Field label={t('Search')}>
                {(control) => (
                    <Input
                        {...control}
                        type="search"
                        value={search}
                        onChange={({ target }) => setSearch(target.value)}
                    />
                )}
            </Field>
            {failure && <Failure message={failure} />}
            {entries?.length === 0 && <p className="text-muted-foreground">{t('Nothing matches.')}</p>}
            <ul className="flex flex-col">
                {entries?.map(({ time, level, message, target, ...details }, index) => (
                    <li key={`${time} ${index}`} className="border-t py-2">
                        <details>
                            <summary className="cursor-pointer">
                                <span
                                    className={level === 'error' ? 'font-semibold text-destructive' : 'font-semibold'}
                                >
                                    {level}
                                </span>{' '}
                                <time dateTime={time} className="text-muted-foreground">
                                    {new Date(time).toLocaleTimeString()}
                                </time>{' '}
                                {message}
                            </summary>
                            <pre className="mt-1 text-xs whitespace-pre-wrap">
                                {target}
                                {'\n'}
                                {JSON.stringify(details, null, 2)}
                            </pre>
                        </details>
                    </li>
                ))}
            </ul>
        </>
    );
}

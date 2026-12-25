import { useState } from 'react';
import { enCA, frCA } from 'react-day-picker/locale';

import { YearCombobox } from '@/components/dates/year-combobox';
import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import {
    type DateDraft,
    dateOfDraft,
    type DateParts,
    datePrecisions,
    draftOfDate,
    firstYear,
    lastYear,
    monthName,
    parseDate,
    withParts,
} from '@/lib/dates';
import { type Locale, useTranslation } from '@/lib/i18n';
import type { DatePrecision } from '@/types';

const months = Array.from({ length: 12 }, (_, index) => index + 1);

/** The names of the calendar's days, whose weeks start on Sunday in both. */
const calendarLocales = { en: enCA, fr: frCA } as const satisfies Record<Locale, object>;

/** A day of the calendar. The constructor would take a year before 100 for one of the 20th century. */
function dayOf(year: number, month: number, day: number): Date {
    const date = new Date(2000, 0, 1);
    date.setFullYear(year, month - 1, day);

    return date;
}

type Props = {
    value: string;
    onChange: (value: string) => void;
    precision?: DatePrecision | null;
    onClose: () => void;
};

/**
 * What chooses a date: its precision unless `precision` fixes it, then its year, its month and its day. The date follows
 * each change that leaves it whole, and choosing its last part closes the popover.
 */
export function DatePanel({ value, onChange, precision: fixed, onClose }: Props) {
    const t = useTranslation();
    const [draft, setDraft] = useState(() => draftOfDate(value, fixed));
    const today = new Date();
    const { precision } = draft;
    /** What it shows while a part isn't known: today’s. */
    const year = draft.year ?? today.getFullYear();
    const month = draft.month ?? today.getMonth() + 1;
    const chosen = parseDate(value);

    const change = (changed: DateDraft) => {
        setDraft(changed);
        const date = dateOfDraft(changed);
        if (date && date !== value) onChange(date);
    };
    const choose = (parts: DateParts) => {
        change(withParts(draft, parts));
        onClose();
    };

    return (
        <>
            {!fixed && (
                <SegmentedControl<DatePrecision>
                    value={precision}
                    onValueChange={(precision) => precision && change({ ...draft, precision })}
                    aria-label={t('properties.precision')}
                    className="flex"
                >
                    {datePrecisions.map((precision) => (
                        <SegmentedControlItem key={precision} value={precision} className="flex-1">
                            {t(`dates.${precision}`)}
                        </SegmentedControlItem>
                    ))}
                </SegmentedControl>
            )}
            <div className="flex gap-2">
                {precision === 'day' && (
                    <Select<string>
                        value={String(month)}
                        onValueChange={(chosen) => chosen && change(withParts(draft, { month: Number(chosen) }))}
                        items={months.map((month) => ({ value: String(month), label: monthName(month, t.locale) }))}
                    >
                        <SelectTrigger aria-label={t('dates.month')} className="min-w-0 flex-1 capitalize">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                            {months.map((month) => (
                                <SelectItem key={month} value={String(month)} className="capitalize">
                                    {monthName(month, t.locale)}
                                </SelectItem>
                            ))}
                        </SelectContent>
                    </Select>
                )}
                <div className="min-w-0 flex-1">
                    <YearCombobox
                        // Another list opens with each precision.
                        key={precision}
                        value={precision === 'year' ? draft.year : year}
                        onChange={(year) => change(withParts(draft, { year }))}
                        onChosen={precision === 'year' ? onClose : undefined}
                        startsOpen={fixed === 'year'}
                    />
                </div>
            </div>
            {precision === 'month' && (
                <div role="group" aria-label={t('dates.month')} className="grid grid-cols-3 gap-1">
                    {months.map((month) => {
                        const isChosen = chosen?.month === month && chosen.year === year;

                        return (
                            <Button
                                key={month}
                                type="button"
                                variant={isChosen ? 'default' : 'ghost'}
                                aria-pressed={isChosen}
                                onClick={() => choose({ year, month })}
                                className="px-1 font-normal capitalize"
                            >
                                {monthName(month, t.locale)}
                            </Button>
                        );
                    })}
                </div>
            )}
            {precision === 'day' && (
                <Calendar
                    mode="single"
                    locale={calendarLocales[t.locale]}
                    month={dayOf(year, month, 1)}
                    // The arrow keys reached another month: the date stays until a day is chosen there.
                    onMonthChange={(shown) =>
                        setDraft({ precision, year: shown.getFullYear(), month: shown.getMonth() + 1 })
                    }
                    startMonth={dayOf(firstYear, 1, 1)}
                    endMonth={dayOf(lastYear, 12, 31)}
                    disabled={{ before: dayOf(firstYear, 1, 1), after: dayOf(lastYear, 12, 31) }}
                    selected={chosen?.month && chosen.day ? dayOf(chosen.year, chosen.month, chosen.day) : undefined}
                    onDayClick={(day) =>
                        choose({ year: day.getFullYear(), month: day.getMonth() + 1, day: day.getDate() })
                    }
                />
            )}
            {value && (
                <button
                    type="button"
                    onClick={() => {
                        onChange('');
                        onClose();
                    }}
                    className="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 relative self-start rounded-sm text-xs font-medium underline underline-offset-4 outline-none after:absolute after:-inset-3 focus-visible:ring-[3px]"
                >
                    {t('dates.clear')}
                </button>
            )}
        </>
    );
}

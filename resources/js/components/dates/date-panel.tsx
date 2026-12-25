import { useRef, useState } from 'react';
import { enCA, frCA } from 'react-day-picker/locale';

import { DateChoices } from '@/components/dates/date-choices';
import { DateSteps } from '@/components/dates/date-steps';
import { YearPicker } from '@/components/dates/year-picker';
import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import {
    type DateParts,
    datePrecisions,
    firstYear,
    lastYear,
    monthAfter,
    monthName,
    parseDate,
    precisionOf,
    writeDate,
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
    /** Called with the date, once its last part is chosen. */
    onChoose: (value: string) => void;
    precision?: DatePrecision | null;
};

/**
 * What chooses a date: its precision unless `precision` fixes it, then its last part, in the month or the year shown.
 * Going to another month or year leaves the date as it is until that last part is chosen.
 */
export function DatePanel({ value, onChoose, precision: fixed }: Props) {
    const t = useTranslation();
    const chosen = parseDate(value);
    const [precision, setPrecision] = useState<DatePrecision>(fixed ?? precisionOf(value) ?? 'day');
    const [{ year, month }, setShown] = useState(() => {
        const today = new Date();

        return { year: chosen?.year ?? today.getFullYear(), month: chosen?.month ?? today.getMonth() + 1 };
    });
    /** The part above the last one that is being chosen, in place of the last one. */
    const [changing, setChanging] = useState<'year' | 'month' | null>(null);
    /** Whether the year was just chosen: its button, back in place, takes the focus. */
    const [isBack, setIsBack] = useState(false);
    const monthButton = useRef<HTMLButtonElement>(null);

    const choose = (parts: DateParts) => onChoose(writeDate(parts));
    const showsMonths = precision === 'month' || changing === 'month';
    const before = monthAfter({ year, month }, showsMonths ? -12 : -1);
    const after = monthAfter({ year, month }, showsMonths ? 12 : 1);

    return (
        <>
            {!fixed && (
                <SegmentedControl<DatePrecision>
                    value={precision}
                    onValueChange={(precision) => {
                        if (!precision) return;
                        setPrecision(precision);
                        setChanging(null);
                        setIsBack(false);
                    }}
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
            {precision === 'year' && (
                <YearPicker year={year} chosen={chosen?.year} onChoose={(year) => choose({ year })} />
            )}
            {precision !== 'year' && changing === 'year' && (
                <YearPicker
                    year={year}
                    chosen={year}
                    onChoose={(year) => {
                        setShown({ year, month });
                        setChanging(null);
                        setIsBack(true);
                    }}
                    takesFocus
                />
            )}
            {precision !== 'year' && changing !== 'year' && (
                <DateSteps
                    previous={{
                        label: t(showsMonths ? 'dates.previous_year' : 'dates.previous_month'),
                        disabled: !before,
                        onClick: () => before && setShown(before),
                    }}
                    next={{
                        label: t(showsMonths ? 'dates.next_year' : 'dates.next_month'),
                        disabled: !after,
                        onClick: () => after && setShown(after),
                    }}
                >
                    {precision === 'day' && (
                        <Button
                            ref={monthButton}
                            type="button"
                            variant="outline"
                            size="sm"
                            aria-label={t('dates.month_shown', { month: monthName(month, t.locale) })}
                            aria-expanded={changing === 'month'}
                            onClick={() => setChanging(changing === 'month' ? null : 'month')}
                            className="px-2 capitalize"
                        >
                            {monthName(month, t.locale)}
                        </Button>
                    )}
                    <Button
                        data-starts-focused
                        type="button"
                        variant="outline"
                        size="sm"
                        autoFocus={isBack}
                        aria-label={t('dates.year_shown', { year })}
                        onClick={() => setChanging('year')}
                        className="px-2"
                    >
                        {year}
                    </Button>
                </DateSteps>
            )}
            {changing !== 'year' && showsMonths && (
                <DateChoices
                    label={t('dates.month')}
                    choices={months.map((month) => ({ value: month, label: monthName(month, t.locale) }))}
                    chosen={precision === 'day' ? month : chosen?.year === year ? chosen.month : undefined}
                    onChoose={(month) => {
                        if (precision === 'month') return choose({ year, month });
                        setShown({ year, month });
                        setChanging(null);
                        monthButton.current?.focus();
                    }}
                />
            )}
            {precision === 'day' && !changing && (
                <Calendar
                    mode="single"
                    locale={calendarLocales[t.locale]}
                    month={dayOf(year, month, 1)}
                    onMonthChange={(shown) => setShown({ year: shown.getFullYear(), month: shown.getMonth() + 1 })}
                    startMonth={dayOf(firstYear, 1, 1)}
                    endMonth={dayOf(lastYear, 12, 31)}
                    disabled={{ before: dayOf(firstYear, 1, 1), after: dayOf(lastYear, 12, 31) }}
                    selected={chosen?.month && chosen.day ? dayOf(chosen.year, chosen.month, chosen.day) : undefined}
                    onDayClick={(day) =>
                        choose({ year: day.getFullYear(), month: day.getMonth() + 1, day: day.getDate() })
                    }
                />
            )}
        </>
    );
}

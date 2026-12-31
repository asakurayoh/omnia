import type { ComponentProps, ComponentType, ReactNode } from 'react';

import { cn } from '@/lib/utils';

export interface TableProps {
    /** What the table lists, for screen readers. */
    label: string;
    columns: readonly string[];
    /** The cells of a row follow the order of the columns. */
    rows: readonly { key: string | number; cells: readonly ReactNode[] }[];
    /** Renders each row, for a table whose rows do more than show their cells. */
    row?: ComponentType<TableRowProps>;
}

export interface TableRowProps extends ComponentProps<'tr'> {
    /** The key of the row. */
    'data-key': string | number;
    columns: readonly string[];
    cells: readonly ReactNode[];
}

/**
 * A table on a computer, a list of rows on a phone or a tablet, where each value has the name of its column:
 * beside it, or above it when large text leaves no room. Put the buttons of a row in `Actions`.
 *
 * The roles look redundant, but browsers forget them when CSS turns the table into blocks.
 */
export function Table({ label, columns, rows, row: Row = TableRow }: TableProps) {
    return (
        <table
            role="table"
            aria-label={label}
            className="w-full rounded-md border bg-card text-sm max-lg:@container max-lg:block lg:border-separate lg:border-spacing-0"
        >
            <thead role="rowgroup" className="max-lg:sr-only">
                <tr role="row">
                    {columns.map((column) => (
                        <th
                            key={column}
                            role="columnheader"
                            scope="col"
                            className="bg-border/70 px-4 py-2.5 text-left font-semibold first:rounded-tl-md last:rounded-tr-md"
                        >
                            {column}
                        </th>
                    ))}
                </tr>
            </thead>
            <tbody role="rowgroup" className="max-lg:block">
                {rows.map(({ key, cells }) => (
                    <Row key={key} data-key={key} columns={columns} cells={cells} />
                ))}
            </tbody>
        </table>
    );
}

export function TableRow({ columns, cells, className, ...props }: TableRowProps) {
    return (
        <tr
            role="row"
            className={cn(
                'max-lg:block max-lg:border-t max-lg:px-4 max-lg:py-3 max-lg:first:border-t-0 @max-3xs:px-2',
                className,
            )}
            {...props}
        >
            {columns.map((column, index) => (
                <td
                    key={column}
                    role="cell"
                    data-label={column}
                    className="wrap-anywhere max-lg:flex max-lg:justify-between max-lg:gap-4 max-lg:py-1 max-lg:cell-label @max-3xs:flex-col @max-3xs:items-end @max-3xs:gap-0 @max-3xs:text-right lg:border-t lg:px-4 lg:py-2.5"
                >
                    {cells[index]}
                </td>
            ))}
        </tr>
    );
}

/**
 * The buttons of a row. In a list, each one goes on the next line when there is no room beside what precedes it.
 * In a table, a button wraps between its words. Unlike the other values, it never breaks inside one.
 *
 * Put it directly in the cell: `cell-label`, in `app.css`, then wraps the name of the column and the buttons together.
 */
export function Actions({ children }: { children: ReactNode }) {
    return (
        <div data-actions className="flex flex-wrap gap-2 text-center *:max-w-full max-lg:contents lg:wrap-normal">
            {children}
        </div>
    );
}

import { CopyIcon, EllipsisVerticalIcon, GitMergeIcon, HistoryIcon, PencilIcon, Trash2Icon } from 'lucide-react';

import { HistoryButton } from '@/components/activity-log/history-button';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslation } from '@/lib/i18n';

type Props = {
    /** The entity's title, which tells its buttons from those of the other rows. */
    name: string;
    onEdit: () => void;
    onCopy: () => void;
    /** Left out for those who can't merge, which deletes one of the two. */
    onMerge?: () => void;
    onShowHistory: () => void;
    /** Left out for those who can't delete. */
    onDelete?: () => void;
};

/** The actions of an entity's row: side by side or, on a phone, a pencil and a menu with the others. */
export function EntityActions({ name, onEdit, onCopy, onMerge, onShowHistory, onDelete }: Props) {
    const t = useTranslation();

    return (
        <>
            <div className="hidden items-center justify-end md:flex">
                <Button variant="ghost" size="sm" onClick={onEdit}>
                    <PencilIcon />
                    {t('common.edit')}
                </Button>
                <Button
                    variant="ghost"
                    size="icon"
                    aria-label={t('items.copy_name', { name })}
                    onClick={onCopy}
                    className="size-8"
                >
                    <CopyIcon />
                </Button>
                {onMerge && (
                    <Tooltip>
                        <TooltipTrigger
                            render={
                                <Button
                                    variant="ghost"
                                    size="icon"
                                    aria-label={t('entities.merge_title', { name })}
                                    onClick={onMerge}
                                    className="text-muted-foreground size-8"
                                />
                            }
                        >
                            <GitMergeIcon />
                        </TooltipTrigger>
                        <TooltipContent side="bottom">{t('entities.merge')}</TooltipContent>
                    </Tooltip>
                )}
                <HistoryButton name={name} onClick={onShowHistory} />
                {onDelete && (
                    <Button
                        variant="ghost"
                        size="icon"
                        aria-label={t('items.delete_name', { name })}
                        onClick={onDelete}
                        className="text-muted-foreground hover:text-destructive size-8"
                    >
                        <Trash2Icon />
                    </Button>
                )}
            </div>
            <div className="flex items-center justify-end md:hidden">
                <Button
                    variant="ghost"
                    size="icon"
                    aria-label={t('items.edit_title', { name })}
                    onClick={onEdit}
                    className="size-10"
                >
                    <PencilIcon />
                </Button>
                <DropdownMenu>
                    <DropdownMenuTrigger
                        render={
                            <Button
                                variant="ghost"
                                size="icon"
                                aria-label={t('entities.more_actions', { name })}
                                className="size-10"
                            />
                        }
                    >
                        <EllipsisVerticalIcon />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end" className="w-40">
                        <DropdownMenuItem onSelect={onCopy}>
                            <CopyIcon />
                            {t('common.copy')}
                        </DropdownMenuItem>
                        {onMerge && (
                            <DropdownMenuItem onSelect={onMerge}>
                                <GitMergeIcon />
                                {t('entities.merge')}
                            </DropdownMenuItem>
                        )}
                        <DropdownMenuItem onSelect={onShowHistory}>
                            <HistoryIcon />
                            {t('history.label')}
                        </DropdownMenuItem>
                        {onDelete && (
                            <DropdownMenuItem variant="destructive" onSelect={onDelete}>
                                <Trash2Icon />
                                {t('common.delete')}
                            </DropdownMenuItem>
                        )}
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
        </>
    );
}

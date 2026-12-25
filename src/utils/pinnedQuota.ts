import type { QuotaData } from '../types/account';
import { categorizeModel, resolveQuotaModels } from './modelCategory';
import { getGroupWindowPercentage, getModelQuotaDisplay } from './quotaDisplay';

/** Shown until the user pins models in Settings. Models of one family share a quota. */
export const DEFAULT_PINNED_MODELS = [
    'gemini-4-helium',
    'gemini-4-neon',
    'gemini-4-carbon',
    'claude-opus-5-5-medium',
    'gemini-3.8-flash-tiered',
];

/**
 * Free accounts are offered no Claude model; the backend then drops their Claude quota group.
 * The cloud does not list Gemini 4 models per account, only in the description of their quota
 * group. Without a model entry, such a pin is shown only when that description names it, so an
 * account that cannot use the model does not get a made-up percentage.
 */
export function isPinAvailable(selectorId: string, quota: QuotaData | undefined): boolean {
    const codename = /^gemini-4-([a-z]+)/.exec(selectorId.toLowerCase())?.[1];
    if (categorizeModel(selectorId) === 'claude') {
        return getGroupWindowPercentage(quota?.quota_groups, 'claude', 'weekly') !== null;
    }
    if (!codename) return true;
    return (quota?.quota_groups || []).some(group =>
        new RegExp(`\\bgemini ${codename}\\b`, 'i').test(group.description || ''));
}

export interface PinnedQuotaRow {
    id: string;
    label: string;
    percentage: number;
    resetTime?: string;
    isClaude: boolean;
}

/** Quota rows for the compact views (dashboard card, mini window), in pin order. */
export function getPinnedQuotaRows(
    quota: QuotaData | undefined,
    pins: string[] | undefined,
    labelOf: (id: string) => string | undefined,
): PinnedQuotaRow[] {
    return resolveQuotaModels(quota?.models, pins?.length ? pins : DEFAULT_PINNED_MODELS)
        .filter(({ selectorId, model }) => model
            || (/^gemini-4-|^claude/i.test(selectorId) && isPinAvailable(selectorId, quota)))
        .map(({ selectorId, model }) => {
            const id = model?.name ?? selectorId;
            const { percentage, resetTime } = getModelQuotaDisplay(id, model, quota?.quota_groups);
            return {
                id,
                label: model?.display_name || labelOf(id) || id,
                percentage,
                resetTime,
                isClaude: categorizeModel(id) === 'claude',
            };
        });
}

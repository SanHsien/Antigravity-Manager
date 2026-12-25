import type { ModelQuota, QuotaGroup } from '../types/account';

// An exhausted weekly window takes precedence; protection still uses the backend quota.
export function getModelQuotaDisplay(modelId: string, model: ModelQuota | undefined, groups: QuotaGroup[] = []) {
    const name = modelId.toLowerCase();
    const thirdParty = name.startsWith('claude') || name.startsWith('gpt');
    const buckets = (groups || []).filter(group => {
        const groupName = (group?.display_name || '').toLowerCase();
        const isThirdParty = /claude|gpt|3p/.test(groupName)
            || (group?.buckets || []).some(bucket => bucket?.bucket_id?.toLowerCase().includes('3p'));
        return thirdParty ? isThirdParty : name.startsWith('gemini') && !isThirdParty;
    }).flatMap(group => group?.buckets || []);
    const fiveHour = buckets.filter(bucket => /5h|hour/i.test(`${bucket.window} ${bucket.bucket_id}`))
        .reduce<(typeof buckets)[number] | undefined>((chosen, bucket) =>
            !chosen || bucket.remaining_fraction < chosen.remaining_fraction ? bucket : chosen, undefined);
    const weekly = buckets.filter(bucket => /week|7d/i.test(`${bucket.window} ${bucket.bucket_id}`)
        && bucket.remaining_fraction <= 0.001 && Date.parse(bucket.reset_time) > Date.now())
        .reduce<(typeof buckets)[number] | undefined>((chosen, bucket) =>
            !chosen || Date.parse(bucket.reset_time) > Date.parse(chosen.reset_time) ? bucket : chosen, undefined);
    // No model reading and no 5h window (free accounts): the weekly window is the quota.
    const anyWeekly = model ? undefined : buckets.find(bucket => /week|7d/i.test(`${bucket.window} ${bucket.bucket_id}`));
    return {
        percentage: weekly ? 0 : fiveHour ? Math.round(fiveHour.remaining_fraction * 100) : (model?.percentage ?? Math.round((anyWeekly?.remaining_fraction ?? 0) * 100)),
        resetTime: weekly?.reset_time || fiveHour?.reset_time || model?.reset_time || anyWeekly?.reset_time,
        isWeeklyConstrained: !!weekly,
        weeklyResetTime: weekly?.reset_time,
    };
}

/** Remaining percentage of one quota window of the Gemini or the Claude/GPT group, or null. */
export function getGroupWindowPercentage(
    groups: QuotaGroup[] | undefined,
    category: 'gemini' | 'claude',
    window: '5h' | 'weekly',
): number | null {
    for (const group of groups || []) {
        const isThirdParty = /claude|gpt|3p/i.test(group.display_name || '');
        if (isThirdParty !== (category === 'claude')) continue;
        const bucket = group.buckets?.find(b =>
            (window === 'weekly' ? /week|7d/i : /5h|hour/i).test(`${b.window} ${b.bucket_id}`));
        if (typeof bucket?.remaining_fraction === 'number') return Math.round(bucket.remaining_fraction * 100);
    }
    return null;
}

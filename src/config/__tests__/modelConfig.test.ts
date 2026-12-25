/**
 * Standalone assertion script for categorizeModel and getModelProtectionKey.
 *
 * Imports from the standalone utils module (no @lobehub/icons dependency,
 * runs under plain Node.js via npx tsx).
 *
 * Run: npx tsx src/config/__tests__/modelConfig.test.ts
 */
import {
    categorizeModel,
    getModelProtectionKey,
    findQuotaModel,
    findImageQuotaModel,
    resolveQuotaModels,
    type ModelCategory,
} from '../../utils/modelCategory';
import { getGroupWindowPercentage, getModelQuotaDisplay } from '../../utils/quotaDisplay';
import { getPinnedQuotaRows, isPinAvailable } from '../../utils/pinnedQuota';
// Compile-time guard: if findImageQuotaModel is removed from the config re-export,
// the type alias test below fails with TS2724 on `pnpm tsc --noEmit`.
function __noop<T>(): void { const _x: T[] = []; void _x; }
type _ConfigFindImageQuotaModel = typeof import('../../config/modelConfig').findImageQuotaModel;
__noop<_ConfigFindImageQuotaModel>();

let passed = 0;
let failed = 0;

function test(description: string, fn: () => void): void {
    try {
        fn();
        passed++;
    } catch (e: unknown) {
        failed++;
        const msg = e instanceof Error ? e.message : String(e);
        console.error(`  FAIL: ${description}  — ${msg}`);
    }
}

function assertEqual<T>(actual: T, expected: T): void {
    if (actual !== expected) {
        throw new Error(`expected "${expected}", got "${actual}"`);
    }
}

const categorizeCases: Array<[string, ModelCategory]> = [
    // canonical
    ['gemini-3.5-flash', 'gemini-flash'],
    ['gemini-3.1-pro', 'gemini-pro'],
    // physical / variants
    ['gemini-3-flash-agent', 'gemini-flash'],
    ['gemini-3.5-flash-low', 'gemini-flash'],
    ['gemini-3.5-flash-extra-low', 'gemini-flash'],
    ['gemini-pro-agent', 'gemini-pro'],
    ['gemini-3.1-pro-low', 'gemini-pro'],
    // legacy
    ['gemini-3-flash', 'gemini-flash'],
    ['gemini-3-pro-high', 'gemini-pro'],
    ['gemini-3.1-pro-high', 'gemini-pro'],
    ['gemini-3-pro-low', 'gemini-pro'],
    // image split
    ['gemini-3.1-flash-image', 'gemini-flash-image'],
    ['gemini-3-pro-image', 'gemini-pro-image'],
    ['imagen-3.0', 'gemini-pro-image'],
    // claude
    ['claude-sonnet-4-6', 'claude'],
    ['claude-opus-4-6-thinking', 'claude'],
    // edge / other providers
    ['gpt-4o', 'other'],
    ['gpt-oss-120b-medium', 'other'],
];

for (const [name, expected] of categorizeCases) {
    test(`categorizeModel("${name}")`, () => {
        assertEqual(categorizeModel(name), expected);
    });
}

const protectionCases: Array<[string, string | null]> = [
    ['gemini-3.5-flash', 'gemini-3-flash'],
    ['gemini-3.1-pro', 'gemini-3-pro-high'],
    ['gemini-3.1-flash-image', 'gemini-3.1-flash-image'],
    ['gemini-3-pro-image', 'gemini-3-pro-image'],
    ['claude-sonnet-4-6', 'claude'],
    ['gpt-4o', null],
];

for (const [name, expected] of protectionCases) {
    test(`getModelProtectionKey("${name}")`, () => {
        assertEqual(getModelProtectionKey(name), expected);
    });
}

// ── findQuotaModel ──────────────────────────────────────────────────────────

const findCases: Array<[Array<{ name: string }>, ModelCategory, string | null]> = [
    // Pro: preferred chain
    [[{ name: 'gemini-pro-agent' }, { name: 'gemini-3.1-pro-low' }], 'gemini-pro', 'gemini-pro-agent'],
    [[{ name: 'gemini-2.5-pro' }], 'gemini-pro', 'gemini-2.5-pro'],
    // Flash: preferred chain
    [[{ name: 'gemini-3-flash-agent' }, { name: 'gemini-3.5-flash-low' }], 'gemini-flash', 'gemini-3-flash-agent'],
    // Claude: preferred chain
    [[{ name: 'claude-sonnet-4-6' }, { name: 'claude-opus-4-6-thinking' }], 'claude', 'claude-sonnet-4-6'],
    [[{ name: 'claude-opus-4-6-thinking' }], 'claude', 'claude-opus-4-6-thinking'],
    // Empty
    [[], 'gemini-pro', null],
    // Fallback to categorizeModel
    [[{ name: 'gemini-3.5-flash-extra-low' }], 'gemini-flash', 'gemini-3.5-flash-extra-low'],
];

for (const [models, category, expected] of findCases) {
    test(`findQuotaModel(${category}, ${models.length} models)`, () => {
        const result = findQuotaModel(models, category);
        assertEqual(result?.name ?? null, expected);
    });
}

// ── resolveQuotaModels image-selector regression ──────────────────────────────

const imageModels = [{ name: 'gemini-3.1-flash-image', percentage: 80 }];

test('resolveQuotaModels: legacy gemini-3-pro-image resolves flash-image + category:gemini-image', () => {
    const results = resolveQuotaModels(imageModels, ['gemini-3-pro-image']);
    assertEqual(results.length, 1);
    assertEqual(results[0].selectionKey, 'category:gemini-image');
    assertEqual(results[0].model?.name, 'gemini-3.1-flash-image');
});

test('resolveQuotaModels: current gemini-3.1-flash-image resolves same model + key', () => {
    const results = resolveQuotaModels(imageModels, ['gemini-3.1-flash-image']);
    assertEqual(results.length, 1);
    assertEqual(results[0].selectionKey, 'category:gemini-image');
    assertEqual(results[0].model?.name, 'gemini-3.1-flash-image');
});

test('resolveQuotaModels: both image selectors dedupe to one selection', () => {
    const results = resolveQuotaModels(imageModels, ['gemini-3-pro-image', 'gemini-3.1-flash-image']);
    assertEqual(results.length, 1);
    assertEqual(results[0].selectionKey, 'category:gemini-image');
    assertEqual(results[0].model?.name, 'gemini-3.1-flash-image');
});

test('resolveQuotaModels: legacy image selector with no image API model returns unresolved', () => {
    const results = resolveQuotaModels([{ name: 'gemini-3.5-flash', percentage: 50 }], ['gemini-3-pro-image']);
    assertEqual(results.length, 1);
    assertEqual(results[0].selectionKey, 'category:gemini-image');
    assertEqual(results[0].model, undefined);
});

test('resolveQuotaModels: exact match keeps discrete pinned models instead of collapsing into category', () => {
    const models = [
        { name: 'gemini-3.7-flash-low', percentage: 90 },
        { name: 'gemini-3.7-flash-high', percentage: 95 },
        { name: 'gemini-3-flash-agent', percentage: 80 },
    ];
    const results = resolveQuotaModels(models, ['gemini-3.7-flash-low', 'gemini-3.7-flash-high']);
    assertEqual(results.length, 2);
    assertEqual(results[0].selectionKey, 'model:gemini-3.7-flash-low');
    assertEqual(results[0].model?.name, 'gemini-3.7-flash-low');
    assertEqual(results[1].selectionKey, 'model:gemini-3.7-flash-high');
    assertEqual(results[1].model?.name, 'gemini-3.7-flash-high');
});

// ── findImageQuotaModel ───────────────────────────────────────────────────

const imageNameCases: Array<[Array<{ name: string }>, string | null]> = [
    [[{ name: 'gemini-3.1-flash-image' }, { name: 'gemini-3-pro-image' }], 'gemini-3.1-flash-image'],
    [[{ name: 'gemini-3-pro-image' }], 'gemini-3-pro-image'],
    [[{ name: 'gemini-3.5-flash' }], null],
];

for (const [models, expected] of imageNameCases) {
    test(`findImageQuotaModel(${models.length} models)`, () => {
        const result = findImageQuotaModel(models);
        assertEqual(result?.name ?? null, expected);
    });
}

// ── pinned quota rows ──────────────────────────────────────────────────────

test('pinned rows: a Gemini 4 pin uses its group quota, only when the account has the model', () => {
    const later = new Date(Date.now() + 7200000).toISOString();
    const quota = (description: string, buckets: any[], models: any[] = []) => ({
        models, last_updated: 0,
        quota_groups: [{ display_name: 'Gemini Models', description, buckets }],
    });
    const weekly = { bucket_id: 'gemini-weekly', window: 'weekly', remaining_fraction: 0.45, reset_time: later };
    const fiveHour = { bucket_id: 'gemini-5h', window: '5h', remaining_fraction: 0, reset_time: later };
    const pro = quota('Models within this group: Gemini Neon, Gemini Helium', [weekly, fiveHour]);
    const free = quota('Models within this group: Gemini Flash, Gemini Pro', [weekly],
        [{ name: 'gemini-3-flash', percentage: 45, reset_time: later }]);
    const label = (id: string) => id.toUpperCase();

    const rows = getPinnedQuotaRows(pro, ['gemini-4-neon', 'gemini-4-carbon', 'claude-opus-5-5-medium'], label);
    assertEqual(rows.map(r => `${r.label}=${r.percentage}`).join(), 'GEMINI-4-NEON=0');
    assertEqual(rows[0].resetTime, later);
    assertEqual(getPinnedQuotaRows(free, undefined, label).map(r => `${r.id}=${r.percentage}`).join(), 'gemini-3-flash=45');
    assertEqual(getPinnedQuotaRows(undefined, undefined, label).length, 0);
    const claudeGroup = { display_name: 'Claude and GPT models', buckets: [{ bucket_id: '3p-weekly', window: 'weekly', remaining_fraction: 1, reset_time: later }] };
    assertEqual(getPinnedQuotaRows({ ...free, quota_groups: [...free.quota_groups, claudeGroup] }, undefined, label)
        .map(r => `${r.id}=${r.percentage}`).join(), 'claude-opus-5-5-medium=100,gemini-3-flash=45');
    assertEqual(isPinAvailable('claude-opus-5-5-medium', free), false);
    assertEqual(getModelQuotaDisplay('gemini-4-neon', undefined, quota('', [weekly]).quota_groups).percentage, 45);
});

test('group window: read per category, null when the window is missing', () => {
    const groups = [
        { display_name: 'Gemini Models', buckets: [{ bucket_id: 'gemini-weekly', window: 'weekly', remaining_fraction: 0.49, reset_time: '' }] },
        { display_name: 'Claude and GPT models', buckets: [
            { bucket_id: '3p-weekly', window: 'weekly', remaining_fraction: 0, reset_time: '' },
            { bucket_id: '3p-5h', window: '5h', remaining_fraction: 1, reset_time: '' }] },
    ];
    assertEqual(getGroupWindowPercentage(groups, 'claude', '5h'), 100);
    assertEqual(getGroupWindowPercentage(groups, 'claude', 'weekly'), 0);
    assertEqual(getGroupWindowPercentage(groups, 'gemini', 'weekly'), 49);
    assertEqual(getGroupWindowPercentage(groups, 'gemini', '5h'), null);
    assertEqual(getGroupWindowPercentage(undefined, 'claude', '5h'), null);
});

test('findQuotaModel: current models win over whichever comes first', () => {
    const models = [{ name: 'claude-sonnet-5-5-high' }, { name: 'claude-opus-5-5-medium' }, { name: 'gemini-2.5-flash' }, { name: 'gemini-3.8-flash-tiered' }];
    assertEqual(findQuotaModel(models, 'claude')?.name, 'claude-opus-5-5-medium');
    assertEqual(findQuotaModel(models, 'gemini-flash')?.name, 'gemini-3.8-flash-tiered');
});

test('quota display: weekly exhaustion overrides raw 5h without changing protection quota', () => {
    const reset = new Date(Date.now() + 7200000).toISOString();
    const model = { name: 'gemini-3.1-pro-high', percentage: 1, reset_time: reset };
    const groups = [{ display_name: 'Gemini Models', buckets: [
        { bucket_id: 'gemini-weekly', window: 'weekly', remaining_fraction: 0.01, reset_time: reset },
        { bucket_id: 'gemini-5h', window: '5h', remaining_fraction: 1, reset_time: '2030-01-01T00:00:00Z' },
    ] }];
    const display = getModelQuotaDisplay(model.name, model, groups);
    assertEqual(display.percentage, 100);
    assertEqual(display.resetTime, groups[0].buckets[1].reset_time);
    assertEqual(display.isWeeklyConstrained, false);
    assertEqual(model.percentage < 2, true);
    for (const fraction of [0, 0.0005, 0.001]) {
        groups[0].buckets[0].remaining_fraction = fraction;
        const blocked = getModelQuotaDisplay(model.name, model, groups);
        assertEqual(blocked.percentage, 0);
        assertEqual(blocked.resetTime, reset);
        assertEqual(blocked.isWeeklyConstrained, true);
        assertEqual(blocked.weeklyResetTime, reset);
    }
    for (const fraction of [0.0011, 0.00285638, 0.01223943]) {
        groups[0].buckets[0].remaining_fraction = fraction;
        const protectedDisplay = getModelQuotaDisplay(model.name, model, groups);
        assertEqual(protectedDisplay.isWeeklyConstrained, false);
        assertEqual(protectedDisplay.percentage, 100);
    }
    groups[0].buckets[0].remaining_fraction = 0;
    groups[0].buckets[0].reset_time = new Date(Date.now() - 1000).toISOString();
    assertEqual(getModelQuotaDisplay(model.name, model, groups).isWeeklyConstrained, false);
    assertEqual(getModelQuotaDisplay('claude-sonnet-4-6', undefined, groups).isWeeklyConstrained, false);
    assertEqual(getModelQuotaDisplay(model.name, model).percentage, 1);
});

test('quota display: handles undefined/null buckets and groups safely without throwing', () => {
    const model = { name: 'gemini-3.1-pro-high', percentage: 75, reset_time: '2030-01-01T00:00:00Z' };
    const malformedGroups = [
        { display_name: 'Gemini Models' } as any,
        { display_name: 'Claude and GPT models', buckets: null } as any,
        { display_name: 'Other Models', buckets: undefined } as any,
    ];
    const display1 = getModelQuotaDisplay(model.name, model, malformedGroups);
    assertEqual(display1.percentage, 75);
    assertEqual(display1.isWeeklyConstrained, false);

    const display2 = getModelQuotaDisplay(model.name, model, undefined as any);
    assertEqual(display2.percentage, 75);
});

if (failed > 0) {
    throw new Error(`${failed} test(s) failed`);
}

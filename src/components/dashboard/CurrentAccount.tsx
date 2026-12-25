import type { ClientTarget } from '../../utils/dashboardGreeting';
import { CheckCircle, Mail, Diamond, Gem, Circle, Tag, Lock } from 'lucide-react';
import { Account, getAccountTier } from '../../types/account';
import { formatTimeRemaining } from '../../utils/format';
import { getModelConfig, getModelProtectionKey } from '../../config/modelConfig';
import { useConfigStore } from '../../stores/useConfigStore';
import { getPinnedQuotaRows } from '../../utils/pinnedQuota';

interface CurrentAccountProps {
    account: Account | null;
    selectedClient: ClientTarget;
    onClientChange: (client: ClientTarget) => void;
    onSwitch?: () => void;
}

import { useTranslation } from 'react-i18next';

function CurrentAccount({ account, onSwitch, selectedClient, onClientChange }: CurrentAccountProps) {
    const { t } = useTranslation();
    const { config } = useConfigStore();
    const clientTabs = (
        <span className="inline-flex gap-1 rounded-full bg-base-200 p-1">
            {(['classic', 'ide', 'agy'] as const).map((client) => (
                <button key={client} type="button" aria-pressed={client === selectedClient}
                    className={`rounded-full px-2 py-1 text-xs ${client === selectedClient ? 'bg-base-100 shadow-sm' : ''}`}
                    onClick={() => onClientChange(client)}>
                    {{ classic: 'Classic', ide: 'IDE', agy: 'CLI' }[client]}
                </button>
            ))}
        </span>
    );
    if (!account) {
        return (
            <div className="bg-white dark:bg-base-100 rounded-xl p-4 shadow-xs border border-gray-100 dark:border-base-200">
                <h2 className="text-base font-semibold text-gray-900 dark:text-base-content mb-2 flex items-center gap-2">
                    <CheckCircle className="w-4 h-4 text-green-500" />
                    {t('dashboard.current_account')} {clientTabs}
                </h2>
                <div className="text-center py-4 text-gray-400 dark:text-gray-500 text-sm">
                    {t('dashboard.no_active_account')}
                </div>
            </div>
        );
    }

    const quotaRows = getPinnedQuotaRows(
        account.quota,
        config?.pinned_quota_models?.models,
        id => getModelConfig(id)?.label,
    );

    return (
        <div className="bg-white dark:bg-base-100 rounded-xl p-4 shadow-xs border border-gray-100 dark:border-base-200 h-full flex flex-col">
            <h2 className="text-base font-semibold text-gray-900 dark:text-base-content mb-3 flex items-center gap-2">
                <CheckCircle className="w-4 h-4 text-green-500" />
                {t('dashboard.current_account')} {clientTabs}
            </h2>

            <div className="space-y-4 flex-1">
                <div className="flex items-center gap-3 mb-1">
                    <div className="flex items-center gap-2 flex-1 min-w-0">
                        <Mail className="w-3.5 h-3.5 text-gray-400" />
                        <span className="text-sm font-medium text-gray-700 dark:text-gray-300 truncate">{account.email}</span>
                    </div>
                    {/* 订阅类型 */}
                    {(() => {
                        const tier = getAccountTier(account);
                        if (tier === 'ultra') {
                            return (
                                <span className="flex items-center gap-1 px-2 py-0.5 rounded-md bg-gradient-to-r from-purple-600 to-pink-600 text-white text-[10px] font-bold shadow-xs shrink-0">
                                    <Gem className="w-2.5 h-2.5 fill-current" />
                                    ULTRA
                                </span>
                            );
                        } else if (tier === 'pro') {
                            return (
                                <span className="flex items-center gap-1 px-2 py-0.5 rounded-md bg-gradient-to-r from-blue-600 to-indigo-600 text-white text-[10px] font-bold shadow-xs shrink-0">
                                    <Diamond className="w-2.5 h-2.5 fill-current" />
                                    PRO
                                </span>
                            );
                        } else {
                            return (
                                <span className="flex items-center gap-1 px-2 py-0.5 rounded-md bg-gray-100 dark:bg-white/10 text-gray-500 dark:text-gray-400 text-[10px] font-bold shadow-xs border border-gray-200 dark:border-white/10 shrink-0">
                                    <Circle className="w-2.5 h-2.5" />
                                    FREE
                                </span>
                            );
                        }
                    })()}
                    {/* 自定义标签 */}
                    {account.custom_label && (
                        <span className="flex items-center gap-1 px-2 py-0.5 rounded-md bg-orange-100 dark:bg-orange-900/30 text-orange-600 dark:text-orange-400 text-[10px] font-bold shadow-xs shrink-0">
                            <Tag className="w-2.5 h-2.5" />
                            {account.custom_label}
                        </span>
                    )}
                </div>

                {quotaRows.map(row => {
                    const tone = row.percentage < 20 ? 'rose'
                        : row.percentage < 50 ? 'amber' : row.isClaude ? 'cyan' : 'emerald';
                    const text = { rose: 'text-rose-600 dark:text-rose-400', amber: 'text-amber-600 dark:text-amber-400', cyan: 'text-cyan-600 dark:text-cyan-400', emerald: 'text-emerald-600 dark:text-emerald-400' }[tone];
                    const bar = { rose: 'from-rose-400 to-rose-500', amber: 'from-amber-400 to-amber-500', cyan: 'from-cyan-400 to-cyan-500', emerald: 'from-emerald-400 to-emerald-500' }[tone];
                    return (
                        <div key={row.id} className="space-y-1.5">
                            <div className="flex justify-between items-baseline">
                                <span className="text-xs font-medium text-gray-600 dark:text-gray-400 flex items-center gap-1">
                                    {account.protected_models?.includes(getModelProtectionKey(row.id) ?? row.id) && <Lock className="w-2.5 h-2.5 text-rose-500" />}
                                    {row.label}
                                </span>
                                <div className="flex items-center gap-2">
                                    <span className="text-[10px] text-gray-400 dark:text-gray-500"
                                        title={row.resetTime ? `${t('accounts.reset_time')}: ${new Date(row.resetTime).toLocaleString()}` : undefined}>
                                        {row.resetTime ? `R: ${formatTimeRemaining(row.resetTime)}` : t('common.unknown')}
                                    </span>
                                    <span className={`text-xs font-bold ${text}`}>{row.percentage}%</span>
                                </div>
                            </div>
                            <div className="w-full bg-gray-100 dark:bg-base-300 rounded-full h-1.5 overflow-hidden">
                                <div className={`h-full rounded-full transition-all duration-700 bg-gradient-to-r ${bar}`}
                                    style={{ width: `${row.percentage}%` }}></div>
                            </div>
                        </div>
                    );
                })}
            </div>

            {onSwitch && (
                <div className="mt-auto pt-3">
                    <button
                        className="w-full px-3 py-1.5 text-xs text-gray-700 dark:text-gray-300 border border-gray-200 dark:border-base-300 rounded-lg hover:bg-gray-50 dark:hover:bg-base-200 transition-colors"
                        onClick={onSwitch}
                    >
                        {t('dashboard.switch_account')}
                    </button>
                </div>
            )}
        </div>
    );
}

export default CurrentAccount;

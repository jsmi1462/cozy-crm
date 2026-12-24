import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import type { MetricsSummary } from '../types';
import { STATUS_CONFIG } from '../types';
import { Chart } from './Chart';

export function MetricsView() {
  const [metrics, setMetrics] = useState<MetricsSummary | null>(null);
  const [error, setError] = useState('');

  useEffect(() => {
    invoke<MetricsSummary>('get_metrics')
      .then(setMetrics)
      .catch((e) => setError(String(e)));
  }, []);

  if (error) return <p className="p-6 text-sm text-red-600">{error}</p>;
  if (!metrics) return <p className="p-6 text-sm text-cozy-muted">Loading metrics...</p>;

  const stats = [
    { label: 'Total leads', value: metrics.totalLeads },
    { label: 'Conversion rate', value: `${metrics.conversionRate.toFixed(0)}%` },
    { label: 'Contacted in the last 30 days', value: metrics.contactsThisMonth },
    { label: 'Never contacted', value: metrics.neverContactedCount },
  ];

  return (
    <div className="p-6 space-y-6 h-full overflow-auto">
      <h1 className="text-xl font-semibold text-cozy-text">Metrics</h1>
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
        {stats.map((s) => (
          <div key={s.label} className="bg-white p-4 rounded-xl border border-cozy-border">
            <p className="text-2xl font-semibold text-cozy-text">{s.value}</p>
            <p className="text-xs text-cozy-muted mt-1">{s.label}</p>
          </div>
        ))}
      </div>
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <Chart
          title="New leads by month"
          data={metrics.monthlyNewLeads.map((m) => ({ name: m.month, value: m.count }))}
        />
        <Chart
          title="Leads by status"
          data={metrics.statusBreakdown.map((s) => ({
            name: STATUS_CONFIG[s.status]?.label ?? s.status,
            value: s.count,
          }))}
        />
      </div>
    </div>
  );
}

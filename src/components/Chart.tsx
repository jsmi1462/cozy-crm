import { Bar, BarChart, CartesianGrid, ResponsiveContainer, Tooltip, XAxis, YAxis } from 'recharts';

interface ChartProps {
  title: string;
  data: { name: string; value: number }[];
}

export function Chart({ title, data }: ChartProps) {
  return (
    <div className="bg-white p-4 rounded-xl border border-cozy-border">
      <h2 className="text-sm font-semibold text-cozy-text mb-4">{title}</h2>
      {data.length === 0 ? (
        <p className="text-sm text-cozy-muted">No leads yet.</p>
      ) : (
        <ResponsiveContainer width="100%" height={260}>
          <BarChart data={data}>
            <CartesianGrid vertical={false} stroke="var(--color-cozy-border)" />
            <XAxis dataKey="name" tickLine={false} fontSize={12} />
            <YAxis allowDecimals={false} axisLine={false} tickLine={false} width={28} fontSize={12} />
            <Tooltip cursor={{ fill: 'var(--color-warm-50)' }} />
            <Bar
              dataKey="value"
              name="Leads"
              fill="var(--color-warm-600)"
              maxBarSize={48}
              radius={[4, 4, 0, 0]}
              isAnimationActive={false}
            />
          </BarChart>
        </ResponsiveContainer>
      )}
    </div>
  );
}

import { useRef, useEffect } from 'preact/hooks';
import { Chart, registerables } from 'chart.js';
import type { DailyStat } from '../types';

Chart.register(...registerables);

interface UsageChartProps {
  stats: DailyStat[];
  startDate: string;
  endDate: string;
}

interface DailyTotal {
  date: string;
  total: number;
}

export function UsageChart({ stats, startDate, endDate }: UsageChartProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const chartRef = useRef<Chart | null>(null);

  useEffect(() => {
    if (!canvasRef.current) return;

    // Aggregate stats by date
    const dailyTotals = new Map<string, number>();
    
    // Initialize all dates in range
    const start = new Date(startDate);
    const end = new Date(endDate);
    for (let d = new Date(start); d <= end; d.setDate(d.getDate() + 1)) {
      dailyTotals.set(d.toISOString().split('T')[0], 0);
    }
    
    // Sum up active stats only
    for (const stat of stats) {
      const existing = dailyTotals.get(stat.date) || 0;
      dailyTotals.set(stat.date, existing + stat.active_seconds);
    }

    // Convert to sorted array
    const data: DailyTotal[] = Array.from(dailyTotals.entries())
      .map(([date, total]) => ({ date, total }))
      .sort((a, b) => a.date.localeCompare(b.date));

    // Destroy previous chart
    if (chartRef.current) {
      chartRef.current.destroy();
    }

    // Create new chart with OpenCode-style colors
    const ctx = canvasRef.current.getContext('2d');
    if (!ctx) return;

    chartRef.current = new Chart(ctx, {
      type: 'line',
      data: {
        labels: data.map(d => {
          const date = new Date(d.date);
          return date.toLocaleDateString('de-DE', { day: '2-digit', month: '2-digit' });
        }),
        datasets: [{
          label: 'Nutzungszeit',
          data: data.map(d => Math.round(d.total / 60)),
          borderColor: '#22c55e',
          backgroundColor: 'rgba(34, 197, 94, 0.08)',
          fill: true,
          tension: 0.3,
          pointRadius: 2,
          pointHoverRadius: 4,
          pointBackgroundColor: '#22c55e',
          pointBorderColor: '#0a0a0a',
          pointBorderWidth: 1,
          borderWidth: 2,
        }],
      },
      options: {
        responsive: true,
        maintainAspectRatio: false,
        plugins: {
          legend: {
            display: false,
          },
          tooltip: {
            backgroundColor: '#161616',
            titleColor: '#e0e0e0',
            titleFont: {
              family: "'JetBrains Mono', monospace",
              size: 11,
            },
            bodyColor: '#888888',
            bodyFont: {
              family: "'JetBrains Mono', monospace",
              size: 11,
            },
            borderColor: '#252525',
            borderWidth: 1,
            padding: 8,
            displayColors: false,
            callbacks: {
              label: (context) => {
                const minutes = context.raw as number;
                const hours = Math.floor(minutes / 60);
                const mins = minutes % 60;
                return hours > 0 ? `${hours}h ${mins}m` : `${mins}m`;
              },
            },
          },
        },
        scales: {
          x: {
            grid: {
              color: 'rgba(26, 26, 26, 0.8)',
              lineWidth: 1,
            },
            border: {
              display: false,
            },
            ticks: {
              color: '#555555',
              font: {
                family: "'JetBrains Mono', monospace",
                size: 10,
              },
              maxRotation: 0,
              maxTicksLimit: 7,
            },
          },
          y: {
            grid: {
              color: 'rgba(26, 26, 26, 0.8)',
              lineWidth: 1,
            },
            border: {
              display: false,
            },
            ticks: {
              color: '#555555',
              font: {
                family: "'JetBrains Mono', monospace",
                size: 10,
              },
              callback: (value) => {
                const minutes = value as number;
                return minutes >= 60 ? `${Math.floor(minutes / 60)}h` : `${minutes}m`;
              },
            },
            beginAtZero: true,
          },
        },
        interaction: {
          intersect: false,
          mode: 'index',
        },
      },
    });

    return () => {
      if (chartRef.current) {
        chartRef.current.destroy();
        chartRef.current = null;
      }
    };
  }, [stats, startDate, endDate]);

  return (
    <div style={{ height: '200px' }}>
      <canvas ref={canvasRef} />
    </div>
  );
}

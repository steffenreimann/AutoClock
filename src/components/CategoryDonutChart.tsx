import { useRef, useEffect } from 'preact/hooks';
import { Chart, registerables } from 'chart.js';
import { getCategoryColor } from '../types';

Chart.register(...registerables);

interface CategoryData {
  category: string;
  total: number;
}

interface CategoryDonutChartProps {
  data: CategoryData[];
  totalTime: number;
}

export function CategoryDonutChart({ data, totalTime }: CategoryDonutChartProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const chartRef = useRef<Chart | null>(null);

  useEffect(() => {
    if (!canvasRef.current || data.length === 0) return;

    // Destroy previous chart
    if (chartRef.current) {
      chartRef.current.destroy();
    }

    const ctx = canvasRef.current.getContext('2d');
    if (!ctx) return;

    chartRef.current = new Chart(ctx, {
      type: 'doughnut',
      data: {
        labels: data.map(d => d.category.charAt(0).toUpperCase() + d.category.slice(1)),
        datasets: [{
          data: data.map(d => d.total),
          backgroundColor: data.map(d => getCategoryColor(d.category)),
          borderColor: '#1a1a1a',
          borderWidth: 3,
          hoverOffset: 8,
        }],
      },
      options: {
        responsive: true,
        maintainAspectRatio: false,
        cutout: '65%',
        plugins: {
          legend: {
            display: false,
          },
          tooltip: {
            backgroundColor: '#252525',
            titleColor: '#ffffff',
            bodyColor: '#a0a0a0',
            borderColor: '#2a2a2a',
            borderWidth: 1,
            padding: 12,
            callbacks: {
              label: (context) => {
                const seconds = context.raw as number;
                const hours = Math.floor(seconds / 3600);
                const minutes = Math.floor((seconds % 3600) / 60);
                const percentage = totalTime > 0 ? ((seconds / totalTime) * 100).toFixed(1) : 0;
                return hours > 0 
                  ? `${hours}h ${minutes}m (${percentage}%)`
                  : `${minutes}m (${percentage}%)`;
              },
            },
          },
        },
      },
    });

    return () => {
      if (chartRef.current) {
        chartRef.current.destroy();
        chartRef.current = null;
      }
    };
  }, [data, totalTime]);

  if (data.length === 0) {
    return <div class="empty-state">Keine Daten</div>;
  }

  return (
    <div style={{ position: 'relative', height: '200px' }}>
      <canvas ref={canvasRef} />
      <div style={{
        position: 'absolute',
        top: '50%',
        left: '50%',
        transform: 'translate(-50%, -50%)',
        textAlign: 'center',
      }}>
        <div style={{ fontSize: '24px', fontWeight: 600, color: '#ffffff' }}>
          {data.length}
        </div>
        <div style={{ fontSize: '12px', color: '#666666' }}>
          Kategorien
        </div>
      </div>
    </div>
  );
}

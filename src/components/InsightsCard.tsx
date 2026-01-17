import { useMemo } from 'preact/hooks';
import type { DailyStat } from '../types';
import { formatDuration } from '../types';

interface InsightsCardProps {
  currentStats: DailyStat[];
  previousStats: DailyStat[];
  period: 'week' | 'month';
}

interface Insight {
  icon: string;
  text: string;
  type: 'positive' | 'negative' | 'neutral';
}

export function InsightsCard({ currentStats, previousStats, period }: InsightsCardProps) {
  const insights = useMemo(() => {
    const result: Insight[] = [];
    
    // Calculate totals by app for current period
    const currentAppTotals = new Map<string, number>();
    for (const stat of currentStats) {
      const existing = currentAppTotals.get(stat.app_name) || 0;
      currentAppTotals.set(stat.app_name, existing + stat.total_seconds);
    }
    
    // Calculate totals by app for previous period
    const previousAppTotals = new Map<string, number>();
    for (const stat of previousStats) {
      const existing = previousAppTotals.get(stat.app_name) || 0;
      previousAppTotals.set(stat.app_name, existing + stat.total_seconds);
    }
    
    // Calculate totals by category
    const currentCategoryTotals = new Map<string, number>();
    for (const stat of currentStats) {
      const cat = stat.category || 'uncategorized';
      const existing = currentCategoryTotals.get(cat) || 0;
      currentCategoryTotals.set(cat, existing + stat.total_seconds);
    }
    
    const previousCategoryTotals = new Map<string, number>();
    for (const stat of previousStats) {
      const cat = stat.category || 'uncategorized';
      const existing = previousCategoryTotals.get(cat) || 0;
      previousCategoryTotals.set(cat, existing + stat.total_seconds);
    }
    
    // Find biggest changes in app usage
    for (const [app, currentTotal] of currentAppTotals) {
      const previousTotal = previousAppTotals.get(app) || 0;
      
      if (previousTotal > 300) { // Only consider apps with at least 5 min previous usage
        const change = ((currentTotal - previousTotal) / previousTotal) * 100;
        
        if (Math.abs(change) >= 20) {
          const periodText = period === 'week' ? 'letzte Woche' : 'letzten Monat';
          if (change > 0) {
            result.push({
              icon: 'trending-up',
              text: `${Math.round(change)}% mehr Zeit in ${app} als ${periodText}`,
              type: 'neutral',
            });
          } else {
            result.push({
              icon: 'trending-down',
              text: `${Math.round(Math.abs(change))}% weniger Zeit in ${app} als ${periodText}`,
              type: 'neutral',
            });
          }
        }
      }
    }
    
    // Note: Hourly analysis could be added with more granular data
    
    // Total time comparison
    const currentTotal = currentStats.reduce((acc, s) => acc + s.total_seconds, 0);
    const previousTotal = previousStats.reduce((acc, s) => acc + s.total_seconds, 0);
    
    if (previousTotal > 0) {
      const change = ((currentTotal - previousTotal) / previousTotal) * 100;
      const periodText = period === 'week' ? 'letzte Woche' : 'letzten Monat';
      
      if (Math.abs(change) >= 10) {
        if (change > 0) {
          result.push({
            icon: 'clock',
            text: `Insgesamt ${Math.round(change)}% mehr Bildschirmzeit als ${periodText}`,
            type: 'negative',
          });
        } else {
          result.push({
            icon: 'clock',
            text: `Insgesamt ${Math.round(Math.abs(change))}% weniger Bildschirmzeit als ${periodText}`,
            type: 'positive',
          });
        }
      }
    }
    
    // Top app insight
    const topApp = Array.from(currentAppTotals.entries())
      .sort((a, b) => b[1] - a[1])[0];
    
    if (topApp && topApp[1] > 3600) { // More than 1 hour
      result.push({
        icon: 'star',
        text: `Meistgenutzte App: ${topApp[0]} mit ${formatDuration(topApp[1])}`,
        type: 'neutral',
      });
    }
    
    // Development vs Entertainment ratio
    const devTime = currentCategoryTotals.get('development') || 0;
    const entertainmentTime = currentCategoryTotals.get('entertainment') || 0;
    
    if (devTime > 0 && entertainmentTime > 0) {
      const ratio = devTime / entertainmentTime;
      if (ratio > 3) {
        result.push({
          icon: 'code',
          text: 'Super produktiv! 3x mehr Entwicklungszeit als Unterhaltung',
          type: 'positive',
        });
      } else if (ratio < 0.5) {
        result.push({
          icon: 'play',
          text: 'Mehr Unterhaltung als Entwicklung diese Periode',
          type: 'negative',
        });
      }
    }
    
    // Daily average insight
    const days = period === 'week' ? 7 : 30;
    const dailyAvg = currentTotal / days;
    
    if (dailyAvg > 8 * 3600) {
      result.push({
        icon: 'alert-circle',
        text: `Durchschnittlich ${formatDuration(Math.round(dailyAvg))} pro Tag - vielleicht mal eine Pause?`,
        type: 'negative',
      });
    } else if (dailyAvg > 0 && dailyAvg < 2 * 3600) {
      result.push({
        icon: 'check-circle',
        text: `Moderate Nutzung mit ${formatDuration(Math.round(dailyAvg))} pro Tag`,
        type: 'positive',
      });
    }
    
    return result.slice(0, 4); // Limit to 4 insights
  }, [currentStats, previousStats, period]);

  if (insights.length === 0) {
    return (
      <div class="card">
        <div class="card-header">
          <span class="card-title">Insights</span>
        </div>
        <div class="empty-state" style={{ padding: 'var(--space-md)' }}>
          Noch nicht genug Daten fur Insights. Nutze die App weiter!
        </div>
      </div>
    );
  }

  return (
    <div class="card">
      <div class="card-header">
        <span class="card-title">Insights</span>
      </div>
      <div class="list">
        {insights.map((insight, index) => (
          <div 
            key={index}
            class="list-item"
            style={{
              borderLeft: `3px solid ${
                insight.type === 'positive' ? '#10b981' :
                insight.type === 'negative' ? '#ef4444' : '#3b82f6'
              }`,
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-md)' }}>
              <span style={{ 
                fontSize: '18px',
                color: insight.type === 'positive' ? '#10b981' :
                       insight.type === 'negative' ? '#ef4444' : '#3b82f6'
              }}>
                {insight.icon === 'trending-up' && '\u2197'}
                {insight.icon === 'trending-down' && '\u2198'}
                {insight.icon === 'clock' && '\u23F0'}
                {insight.icon === 'star' && '\u2B50'}
                {insight.icon === 'code' && '\u{1F4BB}'}
                {insight.icon === 'play' && '\u25B6'}
                {insight.icon === 'alert-circle' && '\u26A0'}
                {insight.icon === 'check-circle' && '\u2714'}
              </span>
              <span style={{ color: 'var(--text-secondary)' }}>{insight.text}</span>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}

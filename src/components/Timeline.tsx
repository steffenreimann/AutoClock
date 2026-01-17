import { useState, useMemo } from 'preact/hooks';
import { useTimeline } from '../hooks/useTracking';
import { formatTime, formatDuration, getCategoryColor, formatDate } from '../types';
import type { TimelineEntry } from '../types';
import { TimelineBar } from './TimelineBar';
import { TimelineFilters } from './TimelineFilters';

interface HourGroup {
  hour: number;
  label: string;
  entries: TimelineEntry[];
  totalSeconds: number;
}

export function Timeline() {
  const today = new Date().toISOString().split('T')[0];
  const [selectedDate, setSelectedDate] = useState(today);
  const { entries, loading } = useTimeline(selectedDate);

  // Filter states
  const [searchQuery, setSearchQuery] = useState('');
  const [selectedApp, setSelectedApp] = useState('');
  const [selectedCategory, setSelectedCategory] = useState('');

  // Collapsed hours state
  const [collapsedHours, setCollapsedHours] = useState<Set<number>>(new Set());

  // Date navigation
  const navigateDate = (days: number) => {
    const date = new Date(selectedDate);
    date.setDate(date.getDate() + days);
    setSelectedDate(date.toISOString().split('T')[0]);
  };

  // Filter entries
  const filteredEntries = useMemo(() => {
    return entries.filter(entry => {
      const matchesSearch = searchQuery === '' ||
        entry.window_title.toLowerCase().includes(searchQuery.toLowerCase()) ||
        (entry.domain && entry.domain.toLowerCase().includes(searchQuery.toLowerCase()));
      const matchesApp = selectedApp === '' || entry.app_name === selectedApp;
      const matchesCategory = selectedCategory === '' || entry.category === selectedCategory;
      return matchesSearch && matchesApp && matchesCategory;
    });
  }, [entries, searchQuery, selectedApp, selectedCategory]);

  // Group entries by hour
  const hourGroups = useMemo((): HourGroup[] => {
    const groups = new Map<number, TimelineEntry[]>();
    
    filteredEntries.forEach(entry => {
      const hour = new Date(entry.timestamp).getHours();
      if (!groups.has(hour)) {
        groups.set(hour, []);
      }
      groups.get(hour)!.push(entry);
    });

    return Array.from(groups.entries())
      .map(([hour, entries]) => ({
        hour,
        label: `${hour.toString().padStart(2, '0')}:00`,
        entries,
        totalSeconds: entries.reduce((sum, e) => sum + e.duration_seconds, 0),
      }))
      .sort((a, b) => b.hour - a.hour);
  }, [filteredEntries]);

  // Day stats
  const dayStats = useMemo(() => {
    if (entries.length === 0) return null;
    const totalSeconds = entries.reduce((sum, e) => sum + e.duration_seconds, 0);
    return { totalSeconds, entryCount: entries.length };
  }, [entries]);

  const toggleHour = (hour: number) => {
    setCollapsedHours(prev => {
      const next = new Set(prev);
      if (next.has(hour)) {
        next.delete(hour);
      } else {
        next.add(hour);
      }
      return next;
    });
  };

  return (
    <div>
      {/* Header */}
      <div class="page-header">
        <h1 class="page-title">timeline</h1>
        <div style={{ display: 'flex', alignItems: 'center', gap: 'var(--space-sm)' }}>
          <button class="btn btn-ghost" onClick={() => navigateDate(-1)}>
            {'<'}
          </button>
          <input
            type="date"
            class="input"
            style={{ width: 'auto' }}
            value={selectedDate}
            onChange={(e) => setSelectedDate((e.target as HTMLInputElement).value)}
          />
          <button 
            class="btn btn-ghost" 
            onClick={() => navigateDate(1)}
            disabled={selectedDate === today}
            style={{ opacity: selectedDate === today ? 0.3 : 1 }}
          >
            {'>'}
          </button>
          {selectedDate !== today && (
            <button class="btn" onClick={() => setSelectedDate(today)}>
              heute
            </button>
          )}
        </div>
      </div>

      {/* Day Summary */}
      {dayStats && (
        <div class="card" style={{ marginBottom: 'var(--space-md)' }}>
          <div style={{
            display: 'grid',
            gridTemplateColumns: '1fr 1fr 1fr',
            gap: 'var(--space-lg)',
          }}>
            <div>
              <div class="stat-label">datum</div>
              <div style={{ fontSize: '14px', fontWeight: 500, marginTop: '4px' }}>
                {formatDate(selectedDate)}
              </div>
            </div>
            <div>
              <div class="stat-label">gesamtzeit</div>
              <div class="stat-value mono-accent" style={{ fontSize: '20px' }}>
                {formatDuration(dayStats.totalSeconds)}
              </div>
            </div>
            <div>
              <div class="stat-label">aktivitaten</div>
              <div style={{ fontSize: '20px', fontWeight: 600, marginTop: '4px' }}>
                {dayStats.entryCount}
              </div>
            </div>
          </div>
        </div>
      )}

      {/* Visual Timeline Bar */}
      {!loading && entries.length > 0 && (
        <div class="card" style={{ marginBottom: 'var(--space-md)' }}>
          <div class="card-header">
            <span class="card-title">tagesubersicht</span>
          </div>
          <TimelineBar entries={entries} />
        </div>
      )}

      {/* Filters */}
      <TimelineFilters
        entries={entries}
        searchQuery={searchQuery}
        onSearchChange={setSearchQuery}
        selectedApp={selectedApp}
        onAppChange={setSelectedApp}
        selectedCategory={selectedCategory}
        onCategoryChange={setSelectedCategory}
      />

      {/* Timeline Entries */}
      <div class="card" style={{ marginTop: 'var(--space-md)' }}>
        <div class="card-header">
          <span class="card-title">eintr\u00e4ge</span>
          <span style={{ color: 'var(--text-muted)', fontSize: '11px' }}>
            {filteredEntries.length}
            {filteredEntries.length !== entries.length && ` / ${entries.length}`}
          </span>
        </div>

        {loading ? (
          <div class="loading">
            <div class="spinner" />
          </div>
        ) : hourGroups.length > 0 ? (
          <div class="timeline-hours">
            {hourGroups.map((group) => (
              <div key={group.hour} class="hour-group">
                <div class="hour-group-header" onClick={() => toggleHour(group.hour)}>
                  <span class="hour-group-toggle">
                    {collapsedHours.has(group.hour) ? '+' : '-'}
                  </span>
                  <span class="hour-group-label">{group.label}</span>
                  <span class="hour-group-stats">
                    {group.entries.length} | {formatDuration(group.totalSeconds)}
                  </span>
                </div>
                {!collapsedHours.has(group.hour) && (
                  <div class="timeline" style={{ padding: 'var(--space-sm) var(--space-md)' }}>
                    {group.entries.map((entry) => (
                      <div 
                        key={entry.id} 
                        style={{
                          display: 'grid',
                          gridTemplateColumns: '50px 8px 1fr 70px',
                          gap: 'var(--space-sm)',
                          padding: 'var(--space-xs) 0',
                          borderBottom: '1px solid var(--border)',
                          fontSize: '12px',
                          alignItems: 'center',
                          opacity: entry.is_foreground ? 1 : 0.6,
                        }}
                      >
                        <span style={{ 
                          color: 'var(--text-muted)',
                          fontVariantNumeric: 'tabular-nums',
                        }}>
                          {formatTime(entry.timestamp)}
                        </span>
                        <span style={{
                          width: '8px',
                          height: '8px',
                          borderRadius: '2px',
                          background: getCategoryColor(entry.category),
                        }} />
                        <div style={{ overflow: 'hidden' }}>
                          <span style={{ fontWeight: 500 }}>
                            {entry.app_name}
                          </span>
                          {!entry.is_foreground && entry.is_visible && (
                            <span style={{
                              fontSize: '9px',
                              color: 'var(--text-muted)',
                              marginLeft: '6px',
                            }}>
                              [bg]
                            </span>
                          )}
                          <div style={{
                            color: 'var(--text-muted)',
                            fontSize: '11px',
                            overflow: 'hidden',
                            textOverflow: 'ellipsis',
                            whiteSpace: 'nowrap',
                          }}>
                            {entry.domain || entry.window_title}
                          </div>
                        </div>
                        <span style={{
                          color: 'var(--text-secondary)',
                          fontVariantNumeric: 'tabular-nums',
                          textAlign: 'right',
                        }}>
                          {formatDuration(entry.duration_seconds)}
                        </span>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            ))}
          </div>
        ) : (
          <div class="empty-state">
            {entries.length > 0
              ? 'keine treffer fur filter'
              : 'keine daten'}
          </div>
        )}
      </div>
    </div>
  );
}

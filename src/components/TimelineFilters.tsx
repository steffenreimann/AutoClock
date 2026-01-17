import type { TimelineEntry } from '../types';

interface TimelineFiltersProps {
  entries: TimelineEntry[];
  searchQuery: string;
  onSearchChange: (query: string) => void;
  selectedApp: string;
  onAppChange: (app: string) => void;
  selectedCategory: string;
  onCategoryChange: (category: string) => void;
}

export function TimelineFilters({
  entries,
  searchQuery,
  onSearchChange,
  selectedApp,
  onAppChange,
  selectedCategory,
  onCategoryChange,
}: TimelineFiltersProps) {
  const apps = [...new Set(entries.map(e => e.app_name))].sort();
  const categories = [...new Set(entries.map(e => e.category))].sort();

  return (
    <div style={{
      display: 'flex',
      gap: 'var(--space-sm)',
      alignItems: 'center',
    }}>
      <input
        type="text"
        class="input"
        placeholder="suche..."
        value={searchQuery}
        onInput={(e) => onSearchChange((e.target as HTMLInputElement).value)}
        style={{ flex: 2, fontSize: '12px' }}
      />
      <select
        class="input"
        value={selectedApp}
        onChange={(e) => onAppChange((e.target as HTMLSelectElement).value)}
        style={{ flex: 1, fontSize: '12px' }}
      >
        <option value="">alle apps</option>
        {apps.map(app => (
          <option key={app} value={app}>{app}</option>
        ))}
      </select>
      <select
        class="input"
        value={selectedCategory}
        onChange={(e) => onCategoryChange((e.target as HTMLSelectElement).value)}
        style={{ flex: 1, fontSize: '12px' }}
      >
        <option value="">alle kategorien</option>
        {categories.map(cat => (
          <option key={cat} value={cat}>{cat}</option>
        ))}
      </select>
      {(searchQuery || selectedApp || selectedCategory) && (
        <button
          class="btn btn-ghost"
          onClick={() => {
            onSearchChange('');
            onAppChange('');
            onCategoryChange('');
          }}
          style={{ fontSize: '11px', padding: '4px 8px' }}
        >
          reset
        </button>
      )}
    </div>
  );
}

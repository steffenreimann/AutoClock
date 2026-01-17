// Activity types
export interface CurrentActivity {
  app_name: string;
  window_title: string;
  exe_path: string;
  domain: string | null;
  page_title: string | null;
  category: string;
  started_at: string;
  duration_seconds: number;
}

export interface AppUsageStat {
  app_name: string;
  category: string;
  total_seconds: number;
  active_seconds: number;
  visible_seconds: number;
  percentage: number;
}

export interface CategoryStat {
  category: string;
  color: string;
  total_seconds: number;
  active_seconds: number;
  visible_seconds: number;
  percentage: number;
}

export interface DailyOverview {
  date: string;
  total_seconds: number;
  active_seconds: number;
  visible_seconds: number;
  top_apps: AppUsageStat[];
  categories: CategoryStat[];
}

export interface TimelineEntry {
  id: number;
  timestamp: string;
  app_name: string;
  window_title: string;
  category: string;
  domain: string | null;
  duration_seconds: number;
  is_foreground: boolean;
  is_visible: boolean;
}

export interface VisibleActivity {
  app_name: string;
  window_title: string;
  domain: string | null;
  is_foreground: boolean;
}

export interface Category {
  id: number;
  name: string;
  color: string;
  icon: string | null;
}

export interface DailyStat {
  id: number | null;
  date: string;
  app_name: string;
  category: string | null;
  total_seconds: number;
  active_seconds: number;
  visible_seconds: number;
}

// Browser History types
export interface BrowserHistoryEntry {
  id: number;
  timestamp: string;
  browser: string;
  domain: string;
  url: string | null;
  page_title: string;
  duration_seconds: number;
}

export interface DomainStat {
  domain: string;
  total_seconds: number;
  visit_count: number;
  percentage: number;
}

export interface BrowserStat {
  browser: string;
  total_seconds: number;
  percentage: number;
}

export interface BrowserStats {
  total_time: number;
  total_visits: number;
  top_domains: DomainStat[];
  browsers: BrowserStat[];
  hourly_usage: number[];
}

// Media History types
export interface MediaHistoryEntry {
  id: number;
  timestamp: string;
  app_name: string;
  media_title: string;
  media_artist: string | null;
  duration_seconds: number;
}

export interface ArtistStat {
  artist: string;
  total_seconds: number;
  track_count: number;
  percentage: number;
}

export interface MediaAppStat {
  app_name: string;
  total_seconds: number;
  percentage: number;
}

export interface MediaStats {
  total_time: number;
  total_tracks: number;
  top_artists: ArtistStat[];
  top_apps: MediaAppStat[];
  hourly_usage: number[];
}

// Active Media Session (for sidebar control)
export interface ActiveMediaSession {
  id: string;
  app_name: string;
  title: string;
  artist: string | null;
  album: string | null;
  is_playing: boolean;
}

// App Detail types
export interface AppDetailStats {
  app_name: string;
  category: string;
  total_time: number;
  active_time: number;
  visible_time: number;
  session_count: number;
  avg_session_duration: number;
  first_used: string;
  last_used: string;
  daily_usage: AppDailyUsage[];
  hourly_usage: number[];
  top_windows: WindowStat[];
}

export interface AppDailyUsage {
  date: string;
  active_seconds: number;
  visible_seconds: number;
}

export interface WindowStat {
  window_title: string;
  total_seconds: number;
  percentage: number;
}

// Utility functions
export function formatDuration(seconds: number): string {
  if (seconds < 60) {
    return `${seconds}s`;
  }
  
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = seconds % 60;
  
  if (hours > 0) {
    return `${hours}h ${minutes}m`;
  }
  
  return `${minutes}m ${secs}s`;
}

export function formatTime(timestamp: string): string {
  const date = new Date(timestamp);
  return date.toLocaleTimeString('de-DE', { hour: '2-digit', minute: '2-digit' });
}

export function formatDate(date: string): string {
  return new Date(date).toLocaleDateString('de-DE', {
    weekday: 'long',
    year: 'numeric',
    month: 'long',
    day: 'numeric'
  });
}

export function getCategoryColor(category: string): string {
  const colors: Record<string, string> = {
    development: '#10b981',
    browser: '#3b82f6',
    communication: '#8b5cf6',
    entertainment: '#f59e0b',
    productivity: '#06b6d4',
    uncategorized: '#6b7280',
  };
  return colors[category] || colors.uncategorized;
}

export function getCategoryIcon(category: string): string {
  const icons: Record<string, string> = {
    development: 'code',
    browser: 'globe',
    communication: 'message-circle',
    entertainment: 'play',
    productivity: 'briefcase',
    uncategorized: 'help-circle',
  };
  return icons[category] || icons.uncategorized;
}

import { useState, useEffect, useCallback } from 'preact/hooks';
import { invoke } from '@tauri-apps/api/core';
import type { CurrentActivity, DailyOverview, TimelineEntry, Category, DailyStat, BrowserHistoryEntry, BrowserStats, VisibleActivity, MediaHistoryEntry, MediaStats, ActiveMediaSession, AppDetailStats } from '../types';

export function useCurrentActivity() {
  const [activity, setActivity] = useState<CurrentActivity | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      console.log('[useCurrentActivity] Fetching...');
      const data = await invoke<CurrentActivity | null>('get_current_activity');
      console.log('[useCurrentActivity] Got data:', data);
      setActivity(data);
      setError(null);
    } catch (e) {
      console.error('[useCurrentActivity] Error:', e);
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    console.log('[useCurrentActivity] Setting up interval');
    refresh();
    const interval = setInterval(refresh, 1000);
    return () => {
      console.log('[useCurrentActivity] Cleaning up interval');
      clearInterval(interval);
    };
  }, [refresh]);

  return { activity, loading, error, refresh };
}

export function useTodayStats() {
  const [stats, setStats] = useState<DailyOverview | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const data = await invoke<DailyOverview>('get_today_stats');
      setStats(data);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
    const interval = setInterval(refresh, 5000);
    return () => clearInterval(interval);
  }, [refresh]);

  return { stats, loading, error, refresh };
}

export function useTimeline(date: string) {
  const [entries, setEntries] = useState<TimelineEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setLoading(true);
      const data = await invoke<TimelineEntry[]>('get_timeline', { date });
      setEntries(data);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, [date]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return { entries, loading, error, refresh };
}

export function useCategories() {
  const [categories, setCategories] = useState<Category[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const fetch = async () => {
      try {
        const data = await invoke<Category[]>('get_categories');
        setCategories(data);
        setError(null);
      } catch (e) {
        setError(String(e));
      } finally {
        setLoading(false);
      }
    };
    fetch();
  }, []);

  const setAppCategory = useCallback(async (exeName: string, category: string) => {
    try {
      await invoke('set_app_category', { exeName, category });
    } catch (e) {
      setError(String(e));
    }
  }, []);

  return { categories, loading, error, setAppCategory };
}

export function useTrackingStatus() {
  const [isTracking, setIsTracking] = useState(true);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const fetch = async () => {
      try {
        const status = await invoke<boolean>('get_tracking_status');
        setIsTracking(status);
      } catch (e) {
        console.error('Failed to get tracking status:', e);
      } finally {
        setLoading(false);
      }
    };
    fetch();
  }, []);

  const toggleTracking = useCallback(async () => {
    try {
      const newStatus = await invoke<boolean>('toggle_tracking');
      setIsTracking(newStatus);
      return newStatus;
    } catch (e) {
      console.error('Failed to toggle tracking:', e);
      return isTracking;
    }
  }, [isTracking]);

  return { isTracking, loading, toggleTracking };
}

export function usePeriodStats(startDate: string, endDate: string) {
  const [stats, setStats] = useState<DailyStat[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const fetch = async () => {
      try {
        setLoading(true);
        const data = await invoke<DailyStat[]>('get_stats_for_period', { startDate, endDate });
        setStats(data);
        setError(null);
      } catch (e) {
        setError(String(e));
      } finally {
        setLoading(false);
      }
    };
    fetch();
  }, [startDate, endDate]);

  return { stats, loading, error };
}

export function useBrowserHistory(startDate: string, endDate: string) {
  const [entries, setEntries] = useState<BrowserHistoryEntry[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      setLoading(true);
      const data = await invoke<BrowserHistoryEntry[]>('get_browser_history', { startDate, endDate });
      setEntries(data);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, [startDate, endDate]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return { entries, loading, error, refresh };
}

export function useBrowserStats(startDate: string, endDate: string) {
  const [stats, setStats] = useState<BrowserStats | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const fetch = async () => {
      try {
        setLoading(true);
        const data = await invoke<BrowserStats>('get_browser_stats', { startDate, endDate });
        setStats(data);
        setError(null);
      } catch (e) {
        setError(String(e));
      } finally {
        setLoading(false);
      }
    };
    fetch();
  }, [startDate, endDate]);

  return { stats, loading, error };
}

export function useVisibleActivities() {
  const [activities, setActivities] = useState<VisibleActivity[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const data = await invoke<VisibleActivity[]>('get_visible_activities');
      setActivities(data);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
    const interval = setInterval(refresh, 1000);
    return () => clearInterval(interval);
  }, [refresh]);

  return { activities, loading, error, refresh };
}

export function useMediaHistory(startDate: string, endDate: string) {
  const [entries, setEntries] = useState<MediaHistoryEntry[]>([]);
  const [initialLoading, setInitialLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const data = await invoke<MediaHistoryEntry[]>('get_media_history', { startDate, endDate });
      setEntries(data);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setInitialLoading(false);
    }
  }, [startDate, endDate]);

  useEffect(() => {
    // Show loading only on initial load or period change
    setInitialLoading(true);
    refresh();
    // Auto-refresh every 3 seconds (silent update)
    const interval = setInterval(refresh, 3000);
    return () => clearInterval(interval);
  }, [refresh]);

  return { entries, loading: initialLoading, error, refresh };
}

export function useMediaStats(startDate: string, endDate: string) {
  const [stats, setStats] = useState<MediaStats | null>(null);
  const [initialLoading, setInitialLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const data = await invoke<MediaStats>('get_media_stats', { startDate, endDate });
      setStats(data);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setInitialLoading(false);
    }
  }, [startDate, endDate]);

  useEffect(() => {
    // Show loading only on initial load or period change
    setInitialLoading(true);
    refresh();
    // Auto-refresh every 3 seconds (silent update)
    const interval = setInterval(refresh, 3000);
    return () => clearInterval(interval);
  }, [refresh]);

  return { stats, loading: initialLoading, error, refresh };
}

export function useActiveMediaSessions() {
  const [sessions, setSessions] = useState<ActiveMediaSession[]>([]);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const data = await invoke<ActiveMediaSession[]>('get_active_media_sessions');
      setSessions(data);
      setError(null);
    } catch (e) {
      setError(String(e));
    }
  }, []);

  const controlMedia = useCallback(async (sessionId: string, action: 'play' | 'pause' | 'toggle' | 'next' | 'previous') => {
    try {
      await invoke('control_media_session', { sessionId, action });
      // Refresh after control action
      setTimeout(refresh, 100);
    } catch (e) {
      setError(String(e));
    }
  }, [refresh]);

  useEffect(() => {
    refresh();
    // Auto-refresh every 1 second for real-time updates
    const interval = setInterval(refresh, 1000);
    return () => clearInterval(interval);
  }, [refresh]);

  return { sessions, error, refresh, controlMedia };
}

export function useAppDetailStats(appName: string, startDate: string, endDate: string) {
  const [stats, setStats] = useState<AppDetailStats | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    if (!appName) return;
    try {
      const data = await invoke<AppDetailStats>('get_app_detail_stats', { appName, startDate, endDate });
      setStats(data);
      setError(null);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, [appName, startDate, endDate]);

  useEffect(() => {
    setLoading(true);
    refresh();
  }, [refresh]);

  return { stats, loading, error, refresh };
}

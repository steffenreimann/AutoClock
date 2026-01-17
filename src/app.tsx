import { useState } from 'preact/hooks';
import { createContext, type ComponentChildren } from 'preact';
import { Layout } from './components/Layout';
import { Dashboard } from './components/Dashboard';
import { Timeline } from './components/Timeline';
import { Statistics } from './components/Statistics';
import { BrowserHistory } from './components/BrowserHistory';
import { MediaHistory } from './components/MediaHistory';
import { Settings } from './components/Settings';
import { AppDetail } from './components/AppDetail';
import './styles/global.css';

type Page = 'dashboard' | 'timeline' | 'statistics' | 'browser' | 'media' | 'settings' | 'app-detail';

// Navigation context for opening app details from anywhere
interface NavigationContextType {
  openAppDetail: (appName: string) => void;
  goBack: () => void;
}

export const NavigationContext = createContext<NavigationContextType>({
  openAppDetail: () => {},
  goBack: () => {},
});

export function NavigationProvider({ children, value }: { children: ComponentChildren; value: NavigationContextType }) {
  return <NavigationContext.Provider value={value}>{children}</NavigationContext.Provider>;
}

export function App() {
  const [currentPage, setCurrentPage] = useState<Page>('dashboard');
  const [selectedApp, setSelectedApp] = useState<string | null>(null);
  const [previousPage, setPreviousPage] = useState<Page>('dashboard');

  const openAppDetail = (appName: string) => {
    setPreviousPage(currentPage);
    setSelectedApp(appName);
    setCurrentPage('app-detail');
  };

  const goBack = () => {
    setCurrentPage(previousPage);
    setSelectedApp(null);
  };

  const handleNavigate = (page: string) => {
    setCurrentPage(page as Page);
    if (page !== 'app-detail') {
      setSelectedApp(null);
    }
  };

  const renderPage = () => {
    switch (currentPage) {
      case 'dashboard':
        return <Dashboard />;
      case 'timeline':
        return <Timeline />;
      case 'statistics':
        return <Statistics />;
      case 'browser':
        return <BrowserHistory />;
      case 'media':
        return <MediaHistory />;
      case 'settings':
        return <Settings />;
      case 'app-detail':
        return selectedApp ? <AppDetail appName={selectedApp} onBack={goBack} /> : <Dashboard />;
      default:
        return <Dashboard />;
    }
  };

  return (
    <NavigationProvider value={{ openAppDetail, goBack }}>
      <Layout currentPage={currentPage} onNavigate={handleNavigate}>
        {renderPage()}
      </Layout>
    </NavigationProvider>
  );
}

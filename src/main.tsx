import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { HashRouter } from 'react-router-dom';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';

import App from '@/App';
import '@/lib/i18n';
import '@/index.css';

// react-query: one client for the application. Window-focus refetching is off
// because the source of truth is the local database, not the network:
// invalidation is explicit (see useSeedEvents and the copy counter).
const queryClient = new QueryClient({
  defaultOptions: {
    queries: { retry: 1, refetchOnWindowFocus: false, staleTime: 30_000 },
  },
});

const container = document.getElementById('root');
if (!container) {
  throw new Error('TextDrop: #root is missing from index.html');
}

// Hash routing, not browser routing: the packaged app is served from Tauri's
// asset protocol, where a path like /art/7 has no file behind it. A hash route
// survives a reload and a deep link without depending on an SPA fallback.
createRoot(container).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <HashRouter>
        <App />
      </HashRouter>
    </QueryClientProvider>
  </StrictMode>,
);

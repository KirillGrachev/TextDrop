import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render } from '@testing-library/react';
import type { ReactElement, ReactNode } from 'react';
import { MemoryRouter, Route, Routes, useLocation } from 'react-router-dom';

/**
 * Render a component with the providers the shell normally supplies.
 *
 * Retries are off and garbage collection is immediate so a failing query fails
 * the test instead of silently retrying past the assertion window.
 */
export function renderWithProviders(
  ui: ReactElement,
  { route = '/', path }: { route?: string; path?: string } = {},
) {
  const queryClient = new QueryClient({
    defaultOptions: {
      queries: { retry: false, gcTime: 0, staleTime: 0 },
      mutations: { retry: false },
    },
  });

  function Wrapper({ children }: { children: ReactNode }) {
    // `path` mounts the screen under a real route, so useParams sees the id.
    const screen = path ? (
      <Routes>
        <Route path={path} element={children} />
        {/* A navigation away from the screen is a valid outcome, not a warning. */}
        <Route path="*" element={null} />
      </Routes>
    ) : (
      children
    );
    return (
      <QueryClientProvider client={queryClient}>
        <MemoryRouter initialEntries={[route]}>
          {screen}
          {/* Outside the routes: a navigation away from the screen under test
              must not take the recorder with it. */}
          <LocationProbe />
        </MemoryRouter>
      </QueryClientProvider>
    );
  }

  return { queryClient, ...render(ui, { wrapper: Wrapper }) };
}

/**
 * Current router location as text, so a test can assert a navigation.
 *
 * `renderWithProviders` mounts it next to the screen, under `location-probe`.
 */
function LocationProbe() {
  const location = useLocation();
  return (
    <span data-testid="location-probe" aria-hidden>
      {location.pathname}
      {location.search}
    </span>
  );
}

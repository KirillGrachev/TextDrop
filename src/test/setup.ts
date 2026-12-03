// jest-dom for vitest: assertions such as toBeInTheDocument in component tests.
import '@testing-library/jest-dom/vitest';

// Initialize the real dictionaries so components render actual copy instead of
// translation keys. English is pinned to keep assertions locale-independent.
import i18n from '@/lib/i18n';

void i18n.changeLanguage('en');

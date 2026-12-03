import { Component, type ErrorInfo, type ReactNode } from 'react';

interface ErrorBoundaryProps {
  children: ReactNode;
  /** Localized heading and body, resolved by the caller. */
  title: string;
  message: string;
  retryLabel: string;
}

interface ErrorBoundaryState {
  error: Error | null;
}

/**
 * Last line of defence around the routed screens.
 *
 * Without a boundary, a render error anywhere in a screen unmounted the whole
 * React tree and left an empty WebView with no way back — the window is
 * frameless, so there is not even a reload button.
 */
export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  override state: ErrorBoundaryState = { error: null };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { error };
  }

  override componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error('[TextDrop] render error:', error, info.componentStack);
  }

  private reset = () => this.setState({ error: null });

  override render() {
    const { error } = this.state;
    if (!error) {
      return this.props.children;
    }
    return (
      <div
        role="alert"
        className="m-8 flex flex-col gap-3 rounded-xl border border-border bg-card p-6"
      >
        <h2 className="text-lg font-extrabold text-foreground">{this.props.title}</h2>
        <p className="text-sm text-muted leading-relaxed">{this.props.message}</p>
        <pre className="art-pre overflow-auto max-h-[160px] rounded-lg bg-background p-3 text-[12px] text-muted">
          {error.message}
        </pre>
        <button
          type="button"
          onClick={this.reset}
          className="h-10 w-fit px-5 rounded-lg bg-primary text-white text-sm font-bold hover:brightness-110 transition"
        >
          {this.props.retryLabel}
        </button>
      </div>
    );
  }
}

/** System backend commands: IPC diagnostics and window lifecycle. */
import { invokeCommand } from '@/api/backend';

/** IPC liveness probe. */
export async function ping(): Promise<string> {
  return invokeCommand<string>('ping');
}

/** Binary version for the About screen. */
export async function appVersion(): Promise<string> {
  return invokeCommand<string>('app_version');
}

/** Show the main window once the splash is painted and the store is hydrated. */
export async function showMainWindow(): Promise<void> {
  return invokeCommand<void>('show_main_window');
}

/** Directory with the daily log files, shown in About for bug reports. */
export async function logDirectory(): Promise<string> {
  return invokeCommand<string>('log_directory');
}

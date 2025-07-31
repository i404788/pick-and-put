export function debounce<T extends () => any>(fn: T, delay: number = 300): T {
  let timeout: number;

  return (...args: any[]): any => {
    clearTimeout(timeout);

    timeout = window.setTimeout(() => {
      fn(...args);
    }, delay);
  }
}
export type Status = { unlocked: boolean; setup: boolean; block: boolean; seconds_left: number; elevated: boolean; logs: string[]; rules: string[]; folder: string; sites: string[]; apps: string[] };
export type Run = <T>(cmd: string, args: Record<string, unknown>) => Promise<T | undefined>;

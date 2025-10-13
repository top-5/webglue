import { invoke } from '@tauri-apps/api/core';
import winston from 'winston';
import Transport from 'winston-transport';

// Custom transport to send logs to Rust console
class TauriTransport extends Transport {
    constructor(opts?: Transport.TransportStreamOptions) {
        super(opts);
    }

    log(info: any, callback: () => void) {
        // Send to Rust backend
        invoke('log_from_frontend', { 
            level: info.level,
            message: info.message,
            timestamp: new Date().toISOString()
        }).catch(err => {
            // Fallback to console if Rust not available
            if (typeof console !== 'undefined') {
                console.error('Failed to send log to Rust:', err);
            }
        }).finally(() => {
            callback();
        });
    }
}

// Create Winston logger with both console and Tauri transports
const logger = winston.createLogger({
    level: 'debug',
    format: winston.format.combine(
        winston.format.timestamp({ format: 'HH:mm:ss.SSS' }),
        winston.format.printf(({ timestamp, level, message }) => {
            const levelUpper = level.toUpperCase().padEnd(5);
            return `${timestamp} [${levelUpper}] ${message}`;
        })
    ),
    transports: [
        // Console transport for browser DevTools
        new winston.transports.Console({
            format: winston.format.combine(
                winston.format.colorize(),
                winston.format.timestamp({ format: 'HH:mm:ss.SSS' }),
                winston.format.printf(({ timestamp, level, message }) => {
                    return `${timestamp} [${level}] ${message}`;
                })
            )
        }),
        // Tauri transport for Rust console
        new TauriTransport()
    ]
});

// Export logger instance
export default logger;

// Convenience functions
export const log = {
    debug: (message: string, ...args: any[]) => {
        const msg = args.length > 0 ? `${message} ${JSON.stringify(args)}` : message;
        logger.debug(msg);
    },
    info: (message: string, ...args: any[]) => {
        const msg = args.length > 0 ? `${message} ${JSON.stringify(args)}` : message;
        logger.info(msg);
    },
    warn: (message: string, ...args: any[]) => {
        const msg = args.length > 0 ? `${message} ${JSON.stringify(args)}` : message;
        logger.warn(msg);
    },
    error: (message: string, ...args: any[]) => {
        const msg = args.length > 0 ? `${message} ${JSON.stringify(args)}` : message;
        logger.error(msg);
    }
};

// Override console.log to use Winston
const originalConsoleLog = console.log;
const originalConsoleError = console.error;
const originalConsoleWarn = console.warn;
const originalConsoleInfo = console.info;
const originalConsoleDebug = console.debug;

console.log = (...args: any[]) => {
    originalConsoleLog(...args);
    logger.info(args.map(a => typeof a === 'object' ? JSON.stringify(a) : String(a)).join(' '));
};

console.error = (...args: any[]) => {
    originalConsoleError(...args);
    logger.error(args.map(a => typeof a === 'object' ? JSON.stringify(a) : String(a)).join(' '));
};

console.warn = (...args: any[]) => {
    originalConsoleWarn(...args);
    logger.warn(args.map(a => typeof a === 'object' ? JSON.stringify(a) : String(a)).join(' '));
};

console.info = (...args: any[]) => {
    originalConsoleInfo(...args);
    logger.info(args.map(a => typeof a === 'object' ? JSON.stringify(a) : String(a)).join(' '));
};

console.debug = (...args: any[]) => {
    originalConsoleDebug(...args);
    logger.debug(args.map(a => typeof a === 'object' ? JSON.stringify(a) : String(a)).join(' '));
};

// Initialize logging
logger.info('🚀 Winston logger initialized');

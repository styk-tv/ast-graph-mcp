#!/usr/bin/env node

import { spawn } from 'child_process';
import { platform, arch } from 'os';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';
import { existsSync } from 'fs';

const __dirname = dirname(fileURLToPath(import.meta.url));

// Determine the binary name based on platform
function getBinaryPath() {
  const platformMap = {
    'darwin': 'macos',
    'linux': 'linux',
    'win32': 'windows'
  };

  const archMap = {
    'x64': 'x86_64',
    'arm64': 'aarch64'
  };

  const os = platformMap[platform()] || platform();
  const cpuArch = archMap[arch()] || arch();
  const ext = platform() === 'win32' ? '.exe' : '';

  // Try release build first
  let binaryPath = join(__dirname, '..', 'target', 'release', `ast-graph-mcp${ext}`);

  if (existsSync(binaryPath)) {
    return binaryPath;
  }

  // Try platform-specific binary from npm package
  binaryPath = join(__dirname, '..', 'bin', `ast-graph-mcp-${os}-${cpuArch}${ext}`);

  if (existsSync(binaryPath)) {
    return binaryPath;
  }

  // Fallback to simple name
  return join(__dirname, '..', 'target', 'release', `ast-graph-mcp${ext}`);
}

function main() {
  const binaryPath = getBinaryPath();

  if (!existsSync(binaryPath)) {
    console.error('Error: ast-graph-mcp binary not found.');
    console.error('Please run: npm run build');
    process.exit(1);
  }

  // Pass all arguments to the binary
  const args = process.argv.slice(2);

  const child = spawn(binaryPath, args, {
    stdio: 'inherit',
    env: {
      ...process.env,
      // Set default environment variables
      GRAPH_DB_PATH: process.env.GRAPH_DB_PATH || './.ast-graph/db',
      RUST_LOG: process.env.RUST_LOG || 'info'
    }
  });

  child.on('error', (err) => {
    console.error('Failed to start ast-graph-mcp:', err.message);
    process.exit(1);
  });

  child.on('exit', (code) => {
    process.exit(code || 0);
  });

  // Handle termination signals
  process.on('SIGTERM', () => child.kill('SIGTERM'));
  process.on('SIGINT', () => child.kill('SIGINT'));
}

main();

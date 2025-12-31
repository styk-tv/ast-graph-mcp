#!/usr/bin/env node

import { execSync } from 'child_process';
import { existsSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const rootDir = join(__dirname, '..');

/**
 * Post-install script to ensure the Rust binary is built
 */
async function installBinary() {
  console.log('📦 Installing ast-graph-mcp binary...');

  // Check if Cargo is installed
  try {
    execSync('cargo --version', { stdio: 'ignore' });
  } catch (error) {
    console.error('❌ Cargo not found. Please install Rust: https://rustup.rs/');
    process.exit(1);
  }

  const releaseBinary = join(rootDir, 'target', 'release', 'ast-graph-mcp');

  // Skip if binary already exists
  if (existsSync(releaseBinary) || existsSync(`${releaseBinary}.exe`)) {
    console.log('✅ Binary already exists, skipping build');
    return;
  }

  console.log('🔨 Building Rust binary (this may take a few minutes)...');

  try {
    execSync('cargo build --release', {
      cwd: rootDir,
      stdio: 'inherit'
    });
    console.log('✅ Binary built successfully!');
  } catch (error) {
    console.error('❌ Failed to build binary:', error.message);
    console.error('You can manually build it later with: cargo build --release');
    process.exit(1);
  }
}

installBinary().catch(err => {
  console.error('Installation failed:', err);
  process.exit(1);
});

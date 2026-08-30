#!/usr/bin/env node
/**
 * Maintainer helper: show what is installed on a paired iPhone, and deploy
 * the current tree there.
 *
 *   DEVELOPMENT_TEAM=XXXXXXXXXX node scripts/iphone.mjs
 *   DEVELOPMENT_TEAM=XXXXXXXXXX node scripts/iphone.mjs deploy
 *
 *   node scripts/iphone.mjs -- --device <udid>     if more than one phone is paired
 *   node scripts/iphone.mjs deploy -- --no-launch  install only, leave it closed
 *
 * Requires Xcode, a paired device, and DEVELOPMENT_TEAM (your Apple team ID).
 * A free personal team’s signature lasts about seven days. App Groups are
 * stripped for that device build because a personal team cannot provision
 * `group.com.nobattery.app`; the app then falls back to standard UserDefaults.
 * Paid teams should install from Xcode with the committed entitlements instead.
 */

import { execFileSync, spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync, existsSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const IOS = join(ROOT, 'apps/ios');
const RECEIPT = join(ROOT, '.iphone-deploy.json');
const PROJECT = 'NoBattery.xcodeproj';
const SCHEME = 'NoBattery';
const BUNDLE_ID = 'com.nobattery.app';
const TEAM = process.env.DEVELOPMENT_TEAM;
const APP = 'build/Build/Products/Release-iphoneos/NoBattery.app';
const APP_ENTITLEMENTS = join(IOS, 'NoBattery/NoBattery.entitlements');
const WIDGET_ENTITLEMENTS = join(IOS, 'Widgets/Widgets.entitlements');

const SIGNATURE_DAYS = 7;
const APP_SOURCES = ['apps/ios', 'crates/core', 'testdata', 'assets/alarms'];

function developerDir() {
  try {
    return execFileSync('xcode-select', ['-p'], { encoding: 'utf8' }).trim();
  } catch {
    return '/Applications/Xcode.app/Contents/Developer';
  }
}

const env = { ...process.env, DEVELOPER_DIR: developerDir() };

const EMPTY_ENTITLEMENTS =
  '<?xml version="1.0" encoding="UTF-8"?>\n' +
  '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">\n' +
  '<plist version="1.0">\n  <dict>\n  </dict>\n</plist>\n';

const args = process.argv.slice(2);
const command = args.find((a) => !a.startsWith('--')) ?? 'status';
const flag = (name) => args.includes(`--${name}`);
const value = (name) => {
  const i = args.indexOf(`--${name}`);
  return i === -1 ? undefined : args[i + 1];
};

const c = {
  dim: (s) => `\x1b[2m${s}\x1b[0m`,
  bold: (s) => `\x1b[1m${s}\x1b[0m`,
  green: (s) => `\x1b[32m${s}\x1b[0m`,
  yellow: (s) => `\x1b[33m${s}\x1b[0m`,
  red: (s) => `\x1b[31m${s}\x1b[0m`,
};

function git(...a) {
  return execFileSync('git', a, { cwd: ROOT, encoding: 'utf8' }).trim();
}

function since(iso) {
  const mins = Math.round((Date.now() - new Date(iso).getTime()) / 60000);
  if (mins < 60) return `${mins}m ago`;
  if (mins < 60 * 24) return `${Math.round(mins / 60)}h ago`;
  return `${Math.round(mins / (60 * 24))}d ago`;
}

function devicectl(argv, { timeout = 30_000 } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'iphone-'));
  const out = join(dir, 'out.json');
  const run = spawnSync('xcrun', ['devicectl', ...argv, '--json-output', out], {
    env,
    timeout,
    encoding: 'utf8',
  });
  try {
    const json = existsSync(out) ? JSON.parse(readFileSync(out, 'utf8')) : null;
    return { json, status: run.status, stderr: run.stderr ?? '' };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function findDevice() {
  const wanted = value('device');
  const { json } = devicectl(['list', 'devices']);
  const all = (json?.result?.devices ?? [])
    .filter((d) => (d.deviceProperties?.reality ?? d.hardwareProperties?.reality) === 'physical')
    .map((d) => ({
      id: d.identifier,
      udid: d.hardwareProperties?.udid,
      name: d.deviceProperties?.name ?? 'iPhone',
      state: d.connectionProperties?.tunnelState ?? 'unknown',
      lastSeen: d.connectionProperties?.lastConnectionDate,
    }));

  if (wanted) {
    const match = all.find((d) => d.id === wanted || d.udid === wanted);
    if (!match) fail(`No paired device matching ${wanted}.`);
    return match;
  }
  if (all.length === 0) {
    fail(
      'No physical device is paired with Xcode.\n' +
        'Pair over the local network: Xcode -> Window -> Devices and Simulators.',
    );
  }
  if (all.length > 1) {
    const list = all.map((d) => `  ${d.name}  --device ${d.id}`).join('\n');
    fail(`More than one phone is paired - say which:\n${list}`);
  }
  return all[0];
}

function probe(device) {
  const { json, status } = devicectl(['device', 'info', 'lockState', '--device', device.id], {
    timeout: 60_000,
  });
  if (status !== 0 || !json?.result) return null;
  return { locked: json.result.passcodeRequired === true };
}

function readReceipt() {
  if (!existsSync(RECEIPT)) return null;
  try {
    return JSON.parse(readFileSync(RECEIPT, 'utf8'));
  } catch {
    return null;
  }
}

const isStamped = (build) => typeof build === 'string' && /^\d+\.[0-9a-f]{7,}$/.test(build);

function installedOnDevice(device) {
  const { json } = devicectl([
    'device',
    'info',
    'apps',
    '--device',
    device.id,
    '--bundle-id',
    BUNDLE_ID,
  ]);
  const app = (json?.result?.apps ?? []).find((a) => a.bundleIdentifier === BUNDLE_ID);
  return app ? { version: app.version, build: app.bundleVersion } : null;
}

function fail(message) {
  console.error(`\n${c.red('✗')} ${message}\n`);
  process.exit(1);
}

function status() {
  const device = findDevice();
  const receipt = readReceipt();
  const head = git('rev-parse', '--short', 'HEAD');

  console.log(`\n${c.bold(device.name)}  ${c.dim(device.id)}`);
  const live = probe(device);
  console.log(
    live
      ? `  ${c.green('reachable')}${live.locked ? c.dim(' (locked)') : ''}`
      : `  ${c.dim(`not reachable, last seen ${since(device.lastSeen ?? Date.now())}`)}`,
  );

  if (!receipt) {
    console.log(
      `\n  No install receipt. Either nothing was ever deployed with this tool,\n` +
        `  or the receipt was deleted. Run ${c.bold('node scripts/iphone.mjs deploy')}.\n`,
    );
    return;
  }

  const age = Math.floor((Date.now() - new Date(receipt.installedAt).getTime()) / 86_400_000);
  const daysLeft = SIGNATURE_DAYS - age;

  console.log(`\n${c.bold('Installed')}`);
  console.log(`  ${receipt.commit}  ${receipt.subject}`);
  console.log(
    `  ${receipt.branch}${receipt.dirty ? c.yellow(' + uncommitted changes') : ''}` +
      `  ${c.dim(since(receipt.installedAt))}`,
  );

  if (live) {
    const onPhone = installedOnDevice(device);
    if (!onPhone) {
      console.log(`  ${c.red('not on the phone')} - deleted, or never finished installing`);
    } else if (isStamped(receipt.buildNumber) && onPhone.build !== receipt.buildNumber) {
      console.log(
        `  ${c.yellow(`phone reports build ${onPhone.build}`)} - something else was installed since`,
      );
    }
  }

  console.log(
    `  signature ${
      daysLeft <= 0
        ? c.red('expired - it will not open until reinstalled')
        : daysLeft <= 2
          ? c.yellow(`expires in ${daysLeft}d`)
          : c.dim(`expires in ${daysLeft}d`)
    }`,
  );

  console.log(`\n${c.bold('Since then')}`);
  if (receipt.commit === head && !receipt.dirty) {
    console.log(`  ${c.green('nothing')} - HEAD is what is on the phone`);
  } else {
    const behind = git('log', '--oneline', `${receipt.commit}..HEAD`, '--', ...APP_SOURCES);
    const dirty = git('status', '--porcelain', '--', ...APP_SOURCES);
    if (behind) {
      const lines = behind.split('\n');
      console.log(`  ${c.yellow(`${lines.length} commit(s)`)} touching the app:`);
      for (const line of lines.slice(0, 5)) console.log(`    ${line}`);
      if (lines.length > 5) console.log(c.dim(`    …and ${lines.length - 5} more`));
    }
    if (dirty) {
      console.log(`  ${c.yellow(`${dirty.split('\n').length} uncommitted file(s)`)} in the app`);
    }
    if (!behind && !dirty) {
      console.log(
        `  ${c.green('nothing that reaches the app')} ${c.dim('(HEAD has moved, but not in the iOS app sources)')}`,
      );
    }
  }

  const stale =
    git('log', '--oneline', `${receipt.commit}..HEAD`, '--', ...APP_SOURCES) || receipt.dirty;
  console.log(
    stale
      ? `\n  ${c.bold('node scripts/iphone.mjs deploy')} to put the current tree on the phone\n`
      : '\n',
  );
}

function stripAppGroups() {
  const originals = [];
  for (const path of [APP_ENTITLEMENTS, WIDGET_ENTITLEMENTS]) {
    if (!existsSync(path)) continue;
    const plist = readFileSync(path, 'utf8');
    if (!plist.includes('application-groups')) continue;
    originals.push({ path, plist });
    writeFileSync(path, EMPTY_ENTITLEMENTS);
  }
  if (originals.length > 0) {
    console.log(
      c.dim('  stripped App Groups for the personal-team device build (UserDefaults fallback)'),
    );
  }
  return originals;
}

function restoreEntitlements(originals) {
  for (const { path, plist } of originals) writeFileSync(path, plist);
}

function step(label, argv, opts = {}) {
  console.log(`\n${c.bold(label)} ${c.dim(argv.slice(0, 2).join(' '))}`);
  const run = spawnSync(argv[0], argv.slice(1), {
    cwd: IOS,
    env,
    stdio: opts.quiet ? ['ignore', 'pipe', 'pipe'] : 'inherit',
    encoding: 'utf8',
  });
  if (run.status !== 0 && !opts.tolerate) {
    if (opts.quiet) console.error(run.stdout ?? '', run.stderr ?? '');
    fail(`${label} failed.`);
  }
  return run;
}

function deploy() {
  if (!TEAM) {
    fail(
      'Set DEVELOPMENT_TEAM to your Apple team ID before deploying.\n' +
        '  DEVELOPMENT_TEAM=XXXXXXXXXX node scripts/iphone.mjs deploy',
    );
  }

  const device = findDevice();
  const live = probe(device);
  if (!live) {
    fail(
      `${device.name} did not answer ${c.dim(`(last seen ${since(device.lastSeen ?? Date.now())})`)}.\n` +
        'Unlock it and put it on the same Wi-Fi, or plug it in.',
    );
  }

  if (!existsSync(join(IOS, PROJECT))) {
    fail(`No ${PROJECT} under apps/ios.`);
  }

  const commit = git('rev-parse', '--short', 'HEAD');
  const subject = git('log', '-1', '--format=%s');
  const branch = git('rev-parse', '--abbrev-ref', 'HEAD');
  const dirty = git('status', '--porcelain', '--', ...APP_SOURCES) !== '';
  const buildNumber = `${Math.floor(Date.now() / 1000)}.${commit}`;

  console.log(
    `\n${c.bold('Deploying')} ${commit} ${subject}${dirty ? c.yellow(' (+ uncommitted)') : ''}` +
      `\n  to ${device.name}\n`,
  );

  if (live.locked && !flag('no-launch')) {
    console.log(c.dim('  the phone is locked - it will install, but not open on its own'));
  }

  const originals = stripAppGroups();
  try {
    step('Building Release', [
      'xcodebuild',
      '-project',
      PROJECT,
      '-scheme',
      SCHEME,
      '-configuration',
      'Release',
      '-destination',
      'generic/platform=iOS',
      '-derivedDataPath',
      'build',
      '-allowProvisioningUpdates',
      `DEVELOPMENT_TEAM=${TEAM}`,
      'CODE_SIGN_STYLE=Automatic',
      'ONLY_ACTIVE_ARCH=YES',
      `CURRENT_PROJECT_VERSION=${buildNumber}`,
    ]);
  } finally {
    restoreEntitlements(originals);
  }

  step('Installing', [
    'xcrun',
    'devicectl',
    'device',
    'install',
    'app',
    '--device',
    device.id,
    join(IOS, APP),
  ]);

  if (!flag('no-launch')) {
    const launch = step(
      'Launching',
      ['xcrun', 'devicectl', 'device', 'process', 'launch', '--device', device.id, BUNDLE_ID],
      { tolerate: true, quiet: true },
    );
    if (launch.status !== 0) {
      console.log(c.dim('  could not launch it (phone locked?) - installed fine, tap the icon'));
    }
  }

  writeFileSync(
    RECEIPT,
    `${JSON.stringify(
      {
        commit,
        subject,
        branch,
        dirty,
        buildNumber,
        device: { id: device.id, name: device.name },
        installedAt: new Date().toISOString(),
      },
      null,
      2,
    )}\n`,
  );

  console.log(
    `\n${c.green('✓')} ${commit} is on ${device.name}. ` +
      c.dim(`Signature good for ${SIGNATURE_DAYS} days.`) +
      '\n  First launch after a gap needs the developer trusted under' +
      '\n  Settings -> General -> VPN & Device Management.\n',
  );
}

if (command === 'status') status();
else if (command === 'deploy') deploy();
else fail(`Unknown command "${command}". Use \`status\` or \`deploy\`.`);

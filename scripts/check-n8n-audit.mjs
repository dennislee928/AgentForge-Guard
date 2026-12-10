import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const severity = { info: 0, low: 1, moderate: 2, high: 3, critical: 4 };

function findings(report) {
  if (report?.auditReportVersion !== 2 || !report.vulnerabilities ||
      typeof report.vulnerabilities !== 'object' || Array.isArray(report.vulnerabilities) || report.error) {
    throw new Error('A complete npm audit report is required');
  }
  const out = new Map();
  for (const item of Object.values(report.vulnerabilities)) {
    if (!Array.isArray(item.via)) throw new Error('Invalid npm advisory entry');
    for (const advisory of item.via) {
      if (typeof advisory === 'string') continue;
      if (typeof advisory.url !== 'string' || !Object.hasOwn(severity, advisory.severity)) {
        throw new Error('Invalid npm advisory identity or severity');
      }
      out.set(advisory.url, Math.max(out.get(advisory.url) ?? -1, severity[advisory.severity]));
    }
  }
  return out;
}

export function assertReviewed(baseline, current) {
  const accepted = findings(baseline);
  for (const [url, rank] of findings(current)) {
    if (!accepted.has(url) || rank > accepted.get(url)) {
      throw new Error(`New or escalated development advisory requires owner review: ${url}`);
    }
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const baseline = JSON.parse(await readFile(process.argv[2], 'utf8'));
  const current = JSON.parse(await readFile(process.argv[3], 'utf8'));
  assertReviewed(baseline, current);
  console.log('Development findings match the explicitly accepted advisory baseline');
}

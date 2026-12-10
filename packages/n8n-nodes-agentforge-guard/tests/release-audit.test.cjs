const { test } = require('node:test');
const assert = require('node:assert/strict');

const report = (url, severity = 'high') => ({ auditReportVersion: 2, vulnerabilities: { fixture: { via: [{ url, severity }] } } });

test('release acceptance never covers new advisories, escalated severity or unavailable reports', async () => {
  const { assertReviewed } = await import('../../../scripts/check-n8n-audit.mjs');
  const accepted = report('https://example.test/FAKE-advisory');
  assert.doesNotThrow(() => assertReviewed(accepted, accepted));
  assert.doesNotThrow(() => assertReviewed(accepted, { auditReportVersion: 2, vulnerabilities: {} }));
  assert.throws(() => assertReviewed(accepted, report('https://example.test/FAKE-new-advisory')));
  assert.throws(() => assertReviewed(accepted, report('https://example.test/FAKE-advisory', 'critical')));
  assert.throws(() => assertReviewed(accepted, { error: 'registry unavailable' }));
  assert.throws(() => assertReviewed(accepted, { auditReportVersion: 2, vulnerabilities: [] }));
  assert.throws(() => assertReviewed(accepted, report('https://example.test/FAKE-advisory', '__proto__')));
});

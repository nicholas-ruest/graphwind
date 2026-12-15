import { expect, test } from '@playwright/test';

test.beforeEach(async ({ page }) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.reload();
});

test('honest empty state becomes a matched timeout rehearsal', async ({ page }) => {
  await expect(page.getByRole('heading', { name: 'No trace in the tunnel' })).toBeVisible();
  await page.getByRole('button', { name: /Run rehearsal/ }).click();
  await expect(page.locator('.arm-card')).toHaveCount(2);
  await expect(page.locator('.arm-baseline')).toHaveAttribute('data-verdict', 'unsafe');
  await expect(page.locator('.arm-candidate')).toHaveAttribute('data-verdict', 'safe');
  await page.getByRole('button', { name: 'Jump to first divergence' }).click();
  await expect(page.getByText(/prior receipt returned/)).toBeVisible();
});

test('principal swap abstains without erasing the prior accepted trace', async ({ page }) => {
  await page.getByRole('button', { name: /Run rehearsal/ }).click();
  await page.getByLabel('Fault gust').evaluate((select) => {
    const invalid = document.createElement('option');
    invalid.value = 'invalid_fault';
    invalid.textContent = 'Invalid fault';
    select.append(invalid);
    (select as HTMLSelectElement).value = invalid.value;
  });
  await page.getByRole('button', { name: /Run rehearsal/ }).click();
  await expect(page.locator('#status')).toContainText('Last accepted graph preserved');
  await expect(page.locator('.arm-candidate')).toHaveAttribute('data-verdict', 'safe');
});

test('repair applies and reverts exactly', async ({ page }) => {
  await page.getByRole('button', { name: /Run rehearsal/ }).click();
  await page.getByRole('button', { name: 'Apply repair' }).click();
  await expect(page.getByRole('heading', { name: 'Identity-scoped effect lease applied' })).toBeVisible();
  await page.getByRole('button', { name: 'Revert' }).click();
  await expect(page.getByRole('heading', { name: /add-effect-lease/ })).toBeVisible();
});

test('accepted trace restores after reload', async ({ page }) => {
  await page.getByRole('button', { name: /Run rehearsal/ }).click();
  await expect(page.locator('.arm-card')).toHaveCount(2);
  await page.reload();
  await expect(page.locator('.arm-card')).toHaveCount(2);
  await expect(page.locator('#status')).toContainText('Accepted Support refund');
});

test('malformed persisted data is rejected before rendering', async ({ page }) => {
  await page.evaluate(() => localStorage.setItem('graphwind:accepted:v1', JSON.stringify({
    schemaVersion: 1,
    title: '<img src=x onerror=alert(1)>',
  })));
  await page.reload();
  await expect(page.getByRole('heading', { name: 'No trace in the tunnel' })).toBeVisible();
  await expect.poll(() => page.evaluate(() => localStorage.getItem('graphwind:accepted:v1'))).toBeNull();
});

test('keyboard focus and mobile width stay usable', async ({ page }) => {
  await page.keyboard.press('Tab');
  await expect(page.locator('.skip-link')).toBeFocused();
  await page.getByRole('button', { name: /Run rehearsal/ }).click();
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBe(0);
});

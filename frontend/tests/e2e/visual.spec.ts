import { expect, test } from '@playwright/test';

test('captures the real Rust/WASM rehearsal', async ({ page }, testInfo) => {
  await page.goto('/');
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await page.getByRole('button', { name: /Run rehearsal/ }).click();
  await expect(page.locator('.arm-candidate')).toHaveAttribute('data-verdict', 'safe');
  await page.screenshot({
    path: testInfo.project.name === 'mobile'
      ? '../assets/screenshots/mobile.png'
      : '../assets/screenshots/desktop.png',
    fullPage: true,
  });
});

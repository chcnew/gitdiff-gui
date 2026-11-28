import { test, expect } from "@playwright/test";
test("browser preview and theme persist", async ({ page }) => {
  await page.goto("/");
  await expect(
    page.getByRole("heading", { name: /每一次变更，\s*都清晰可见。/ }),
  ).toBeVisible();
  await expect(
    page.getByRole("button", { name: /打开项目文件夹/ }),
  ).toBeDisabled();
  const theme = await page.locator("html").getAttribute("data-theme");
  await page.getByTitle("切换主题").click();
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute(
    "data-theme",
    theme === "dark" ? "light" : "dark",
  );
  await page.screenshot({
    path: "test-results/welcome-redesign.png",
    animations: "disabled",
  });
  for (const width of [375, 768, 1280]) {
    await page.setViewportSize({ width, height: 800 });
    expect(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= window.innerWidth,
      ),
    ).toBe(true);
    await expect(
      page.getByRole("button", { name: /打开项目文件夹/ }),
    ).toBeVisible();
  }
});
test("desktop IPC flow: diff, stage, edit, save, search, history", async ({
  page,
}) => {
  await page.addInitScript(() => {
    let content = "const value = 2;\n";
    let staged = false;
    const callbacks = new Map();
    let next = 0;
    const win = window as any;
    win.diffRequests = [];
    win.isTauri = true;
    win.__TAURI_INTERNALS__ = {
      metadata: {
        currentWindow: { label: "main" },
        currentWebview: { label: "main" },
      },
      transformCallback: (cb: any) => {
        callbacks.set(++next, cb);
        return next;
      },
      unregisterCallback: () => {},
      invoke: async (command: string, args: any) => {
        switch (command) {
          case "git_available":
            return true;
          case "recent_projects":
            return [];
          case "plugin:dialog|open":
            return "C:/sample";
          case "open_project":
            return { path: "C:/sample", isGit: true, openedAt: "" };
          case "git_status":
            return [
              {
                path: "app.ts",
                status: "M",
                area: staged ? "staged" : "unstaged",
              },
            ];
          case "git_branches":
            return [{ name: "main", current: true }];
          case "git_history":
            return [
              {
                hash: "abc123",
                author: "Tester",
                date: "2026-01-01",
                subject: "Initial commit",
              },
            ];
          case "git_diff":
            win.diffRequests.push(args);
            if (args.area === "history" ? !args.commit : args.commit != null) {
              throw Error("fatal: bad revision ''");
            }
            return {
              patch: "@@ -1 +1 @@\n-const value = 1;\n+const value = 2;\n",
              binary: false,
            };
          case "git_action":
            staged = args.action === "stage";
            return "ok";
          case "file_index":
            return ["app.ts"];
          case "read_file":
            return content;
          case "write_file":
            content = args.content;
            return;
          case "git_commit_files":
            return [{ path: "app.ts", status: "A", area: "history" }];
          case "plugin:event|listen":
            return ++next;
          case "terminal_create":
            return `terminal-${++next}`;
          case "terminal_write":
          case "terminal_resize":
          case "terminal_close":
            return;
          case "cancel_search":
          case "close_project":
          case "plugin:event|unlisten":
            return;
          default:
            throw Error("Unexpected command: " + command);
        }
      },
    };
    win.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
  });
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto("/");
  await page.getByRole("button", { name: /打开项目文件夹/ }).click();
  await expect(page.getByText("源代码管理", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "app.ts 修改" }).click();
  await expect(page.locator(".diff-cell.add")).toContainText(
    "const value = 2;",
  );
  await page.getByTitle("暂存", { exact: true }).click();
  await page.screenshot({ path: "test-results/workspace.png" });
  await expect(
    page.getByRole("button", { name: "拉取", exact: true }),
  ).toBeVisible();
  await expect(
    page.getByRole("button", { name: "推送", exact: true }),
  ).toBeVisible();
  await expect(
    page.getByRole("button", { name: "并排对比", exact: true }),
  ).toBeVisible();
  await expect(
    page.getByRole("button", { name: "行内对比", exact: true }),
  ).toBeVisible();
  await expect(
    page.locator("button").filter({ hasText: /\b(Pull|Push|WORKSPACE)\b/ }),
  ).toHaveCount(0);
  for (const width of [960, 1280]) {
    await page.setViewportSize({ width, height: 800 });
    await expect(
      page.getByRole("button", { name: "推送", exact: true }),
    ).toBeInViewport();
    expect(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= window.innerWidth,
      ),
    ).toBe(true);
  }
  await page.getByTitle("切换主题").click();
  await expect
    .poll(() =>
      page
        .getByRole("button", { name: "推送", exact: true })
        .evaluate((el) => getComputedStyle(el).color),
    )
    .toBe("rgb(224, 232, 239)");
  await page.screenshot({
    path: "test-results/workspace-dark.png",
    animations: "disabled",
  });
  await expect(page.getByTitle("取消暂存", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "编辑文件", exact: true }).click();
  await expect(page.locator(".cm-content")).toContainText("const value = 2;");
  await page.locator(".cm-content").click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type("// changed");
  await page.keyboard.press("Control+s");
  await expect(page.getByRole("status")).toContainText("文件已保存");
  await page.keyboard.press("Control+p");
  await page.getByLabel("搜索关键词").fill("app");
  await expect(page.locator(".search-result")).toContainText("app.ts");
  await page.getByTitle("提交历史").click();
  await page.getByRole("button", { name: "刷新", exact: true }).click();
  await expect(
    page.getByRole("button", { name: "刷新", exact: true }),
  ).toBeEnabled();
  expect(
    await page.evaluate(() => (window as any).diffRequests.at(-1)),
  ).toMatchObject({ area: "unstaged" });
  expect(
    await page.evaluate(() => (window as any).diffRequests.at(-1).commit),
  ).toBeUndefined();
  await expect(page.getByRole("status")).not.toContainText("bad revision");
  await page.getByRole("button", { name: /Initial commit/ }).click();
  await expect(page.locator(".sidebar-scroll")).toContainText("app.ts");
  await page.getByTitle("变更", { exact: true }).click();
  await page.getByRole("button", { name: "行内对比", exact: true }).click();
  await expect
    .poll(() => page.evaluate(() => (window as any).diffRequests.at(-1)))
    .toMatchObject({ area: "history", commit: "abc123", compact: true });
  await page.getByRole("button", { name: "刷新", exact: true }).click();
  await expect(
    page.getByRole("button", { name: "刷新", exact: true }),
  ).toBeEnabled();
  await expect(page.getByRole("status")).not.toContainText("bad revision");
  await page.getByRole("button", { name: "终端", exact: true }).click();
  await expect(page.locator(".terminal-tab")).toHaveCount(1);
  await expect(
    page.getByRole("button", { name: "终端 1", exact: true }),
  ).toBeVisible();
  await page.getByRole("button", { name: "新建", exact: true }).click();
  await expect(page.locator(".terminal-tab")).toHaveCount(2);
  await page.getByRole("button", { name: "关闭终端 2", exact: true }).click();
  await expect(page.locator(".terminal-tab")).toHaveCount(1);
  await page.getByRole("button", { name: "终端", exact: true }).click();
  await expect(page.locator(".terminal-panel")).toBeHidden();
  await page.getByRole("button", { name: "终端", exact: true }).click();
  await expect(page.locator(".terminal-tab")).toHaveCount(1);
  expect(errors).toEqual([]);
});

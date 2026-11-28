import { test, expect } from "@playwright/test";
import { readFileSync } from "node:fs";

const capability = JSON.parse(
  readFileSync("src-tauri/capabilities/default.json", "utf8"),
);

test.beforeEach(async ({ page }) => {
  await page.addInitScript(({ permissions, windows }) => {
    const win = window as any;
    const callbacks = new Map<number, (event: unknown) => Promise<void>>();
    const listeners = new Map<string, number>();
    let next = 0;
    win.isTauri = true;
    win.destroyCalls = 0;
    win.dialogCalls = [];
    win.confirmResponse = "取消";
    win.__TAURI_INTERNALS__ = {
      metadata: {
        currentWindow: { label: "main" },
        currentWebview: { label: "main" },
      },
      transformCallback: (callback: any) => {
        callbacks.set(++next, callback);
        return next;
      },
      unregisterCallback: (id: number) => callbacks.delete(id),
      invoke: async (command: string, args: any) => {
        switch (command) {
          case "plugin:event|listen":
            listeners.set(args.event, args.handler);
            return args.handler;
          case "plugin:event|unlisten":
            return;
          case "plugin:window|destroy":
            if (
              !windows.includes(args.label) ||
              !permissions.includes("core:window:allow-destroy")
            ) {
              throw new Error("window.destroy not allowed");
            }
            win.destroyCalls++;
            return;
          case "plugin:dialog|message":
            win.dialogCalls.push(args);
            return win.confirmResponse;
          case "git_available":
            return true;
          case "recent_projects":
            return [];
          case "plugin:dialog|open":
            return "C:/sample";
          case "open_project":
            return { path: "C:/sample", isGit: false, openedAt: "" };
          case "list_files":
            return [{ path: "a.txt", name: "a.txt", isDir: false }];
          case "read_file":
            return "original text";
          case "close_project":
          case "cancel_search":
            return;
          default:
            throw new Error(`Unexpected command: ${command}`);
        }
      },
    };
    win.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
    win.requestNativeClose = async () => {
      const id = listeners.get("tauri://close-requested");
      if (id === undefined) throw new Error("Close listener missing");
      await callbacks.get(id)!({
        event: "tauri://close-requested",
        id,
        payload: null,
      });
    };
  }, capability);
});

test("title-bar close can destroy the main window without unsaved changes", async ({
  page,
}) => {
  await page.goto("/");
  await expect
    .poll(() => page.evaluate(() => typeof (window as any).requestNativeClose))
    .toBe("function");
  await page.evaluate(() => (window as any).requestNativeClose());
  expect(await page.evaluate(() => (window as any).destroyCalls)).toBe(1);
  expect(await page.evaluate(() => (window as any).dialogCalls)).toEqual([]);
});

test("unsaved edits cancel closing, then Chinese confirmation allows closing", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByRole("button", { name: /打开项目文件夹/ }).click();
  await page.getByRole("button", { name: "a.txt", exact: true }).click();
  await page.locator(".cm-content").click();
  await page.keyboard.type("edited");
  await page.evaluate(() => (window as any).requestNativeClose());
  expect(await page.evaluate(() => (window as any).destroyCalls)).toBe(0);
  await expect(page.locator(".cm-content")).toContainText("edited");
  expect(
    await page.evaluate(() => (window as any).dialogCalls[0]),
  ).toMatchObject({
    title: "未保存的修改",
    buttons: { OkCancelCustom: ["丢弃修改并继续", "取消"] },
  });
  await page.evaluate(() => {
    (window as any).confirmResponse = "丢弃修改并继续";
  });
  await page.evaluate(() => (window as any).requestNativeClose());
  expect(await page.evaluate(() => (window as any).destroyCalls)).toBe(1);
  expect(
    await page.evaluate(() => {
      const event = new Event("beforeunload", { cancelable: true });
      window.dispatchEvent(event);
      return event.defaultPrevented;
    }),
  ).toBe(false);
});

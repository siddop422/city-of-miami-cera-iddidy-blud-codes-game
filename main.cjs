"use strict";

const { app, BrowserWindow, Menu, shell } = require("electron");
const path = require("node:path");

const GAME_FILE = path.join(__dirname, "veyra_vice_miami_open_world (1).html");

function createWindow() {
  const window = new BrowserWindow({
    width: 1366,
    height: 768,
    minWidth: 900,
    minHeight: 600,
    show: false,
    autoHideMenuBar: true,
    backgroundColor: "#05070b",
    title: "Veyra Vice",
    webPreferences: {
      nodeIntegration: false,
      contextIsolation: true,
      sandbox: true,
      webSecurity: true
    }
  });

  window.setMenuBarVisibility(false);

  window.webContents.setWindowOpenHandler(({ url }) => {
    if (url.startsWith("https://")) {
      shell.openExternal(url).catch(() => {});
    }
    return { action: "deny" };
  });

  window.webContents.on("will-navigate", (event, url) => {
    if (!url.startsWith("file://")) event.preventDefault();
  });

  window.once("ready-to-show", () => window.show());
  window.loadFile(GAME_FILE).catch((error) => {
    console.error("Unable to load Veyra Vice:", error);
  });
}

app.whenReady().then(() => {
  app.setAppUserModelId("com.siddop422.veyra-vice");
  Menu.setApplicationMenu(null);
  createWindow();

  app.on("activate", () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on("window-all-closed", () => {
  if (process.platform !== "darwin") app.quit();
});

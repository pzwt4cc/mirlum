export const ICONS = {
  plus: [
    { tag: "path", d: "M12 5v14" },
    { tag: "path", d: "M5 12h14" },
  ],
  close: [
    { tag: "path", d: "M18 6 6 18" },
    { tag: "path", d: "m6 6 12 12" },
  ],
  winMinimize: [{ tag: "path", d: "M5 12h14" }],
  winMaximize: [
    { tag: "rect", x: "5", y: "5", width: "14", height: "14", rx: "1.5" },
  ],
  winRestore: [
    { tag: "rect", x: "4", y: "8", width: "12", height: "12", rx: "1.5" },
    {
      tag: "path",
      d: "M8 8V5.5A1.5 1.5 0 0 1 9.5 4H18.5A1.5 1.5 0 0 1 20 5.5v9A1.5 1.5 0 0 1 18.5 16H16",
    },
  ],
  winClose: [
    { tag: "path", d: "M6 6l12 12" },
    { tag: "path", d: "M18 6L6 18" },
  ],
  chevronLeft: [{ tag: "path", d: "M15 18l-6-6 6-6" }],
  chevronRight: [{ tag: "path", d: "M9 18l6-6-6-6" }],
  chevronUp: [{ tag: "path", d: "M18 15l-6-6-6 6" }],
  chevronDown: [{ tag: "path", d: "m6 9 6 6 6-6" }],
  moreHorizontal: [
    { tag: "circle", cx: "5", cy: "12", r: "1.5" },
    { tag: "circle", cx: "12", cy: "12", r: "1.5" },
    { tag: "circle", cx: "19", cy: "12", r: "1.5" },
  ],
  reload: [
    { tag: "path", d: "M21 12a9 9 0 1 1-2.64-6.36" },
    { tag: "path", d: "M21 3v6h-6" },
  ],
  folder: [
    {
      tag: "path",
      d: "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z",
    },
  ],
  folderPlus: [
    {
      tag: "path",
      d: "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z",
    },
    { tag: "path", d: "M12 10v6" },
    { tag: "path", d: "M9 13h6" },
  ],
  folderOpen: [
    {
      tag: "path",
      d: "m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2",
    },
  ],
  pencil: [
    { tag: "path", d: "M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z" },
  ],
  trash: [
    { tag: "path", d: "M3 6h18" },
    { tag: "path", d: "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" },
    { tag: "path", d: "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" },
  ],
  globe: [
    { tag: "circle", cx: "12", cy: "12", r: "10" },
    { tag: "path", d: "M2 12h20" },
    {
      tag: "path",
      d: "M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10Z",
    },
  ],
  compass: [
    { tag: "circle", cx: "12", cy: "12", r: "10" },
    { tag: "path", d: "m16.24 7.76-2.12 6.36-6.36 2.12 2.12-6.36Z" },
  ],
  star: [
    {
      tag: "path",
      d: "M12 3.5l2.6 5.27 5.82.85-4.21 4.1.99 5.79L12 16.77l-5.2 2.74.99-5.79-4.21-4.1 5.82-.85z",
    },
  ],
  clock: [
    { tag: "circle", cx: "12", cy: "12", r: "9" },
    { tag: "path", d: "M12 7v5l3 2" },
  ],
  download: [
    { tag: "path", d: "M12 4v12" },
    { tag: "path", d: "M7 11l5 5 5-5" },
    { tag: "path", d: "M5 20h14" },
  ],
  shield: [
    { tag: "path", d: "M12 3l7 3v5c0 4.5-3 8.5-7 10-4-1.5-7-5.5-7-10V6l7-3z" },
  ],
  sidebar: [
    { tag: "rect", x: "3", y: "4", width: "18", height: "16", rx: "2" },
    { tag: "path", d: "M9 4v16" },
  ],
  database: [
    { tag: "ellipse", cx: "12", cy: "5", rx: "8", ry: "3" },
    { tag: "path", d: "M4 5v14c0 1.66 3.58 3 8 3s8-1.34 8-3V5" },
    { tag: "path", d: "M4 12c0 1.66 3.58 3 8 3s8-1.34 8-3" },
  ],
  settings: [
    { tag: "circle", cx: "12", cy: "12", r: "3" },
    {
      tag: "path",
      d: "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.01a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51h.01a1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.01a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z",
    },
  ],
  external: [
    { tag: "path", d: "M14 4h6v6" },
    { tag: "path", d: "M10 14L20 4" },
    {
      tag: "path",
      d: "M20 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h5",
    },
  ],
  search: [
    { tag: "circle", cx: "11", cy: "11", r: "7" },
    { tag: "path", d: "m20 20-3.5-3.5" },
  ],
  tab: [
    {
      tag: "path",
      d: "M4 6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2Z",
    },
    { tag: "path", d: "M4 10h16" },
  ],
  arrowRight: [
    { tag: "path", d: "M5 12h14" },
    { tag: "path", d: "m13 6 6 6-6 6" },
  ],
  check: [{ tag: "path", d: "m5 12 5 5L20 7" }],
  copy: [
    { tag: "rect", x: "9", y: "9", width: "13", height: "13", rx: "2" },
    { tag: "path", d: "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" },
  ],
  pin: [
    { tag: "path", d: "M12 17v5" },
    { tag: "path", d: "M8 4h8" },
    { tag: "path", d: "M9 4l-.5 6L6 13v2h12v-2l-2.5-3L15 4" },
  ],
  dockTop: [
    { tag: "rect", x: "3", y: "4", width: "18", height: "16", rx: "2" },
    { tag: "path", d: "M3 9h18" },
  ],
  dockBottom: [
    { tag: "rect", x: "3", y: "4", width: "18", height: "16", rx: "2" },
    { tag: "path", d: "M3 15h18" },
  ],
  incognito: [
    { tag: "path", d: "M3 11h18" },
    { tag: "path", d: "M6 11l1.5-5h9L18 11" },
    { tag: "circle", cx: "8", cy: "16.5", r: "2.5" },
    { tag: "circle", cx: "16", cy: "16.5", r: "2.5" },
    { tag: "path", d: "M10.5 16.5h3" },
  ],
};

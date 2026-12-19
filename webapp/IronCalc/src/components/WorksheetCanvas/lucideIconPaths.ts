export interface IconPathSpec {
  paths: string[];
  stroke?: boolean;
  fill?: boolean;
  strokeWidth?: number;
  flipY?: boolean;
}

// All icons use a 24×24 viewBox.
// stroke=true → ctx.stroke(path), fill=true (default) → ctx.fill(path)
// Most Lucide icons are stroke-based with strokeWidth=2.
export const ICON_PATH_SPECS: Record<string, IconPathSpec> = {
  // The buttons of the autofilter headers
  ListFilter: {
    paths: ["M2 5h20", "M6 12h12", "M9 19h6"],
    stroke: true,
    strokeWidth: 1,
  },
  // ListFilter with a shorter top line, to make room for a dot
  ListFilterActive: {
    paths: ["M12 5H2", "M6 12h12", "M9 19h6"],
    stroke: true,
    strokeWidth: 1,
  },
  ArrowUpAZ: {
    paths: [
      "m3 8 4-4 4 4",
      "M7 4v16",
      "M20 8h-5",
      "M15 10V6.5a2.5 2.5 0 0 1 5 0V10",
      "M15 14h5l-5 6h5",
    ],
    stroke: true,
    strokeWidth: 1,
  },
  ArrowDownAZ: {
    paths: [
      "m3 16 4 4 4-4",
      "M7 20V4",
      "M20 8h-5",
      "M15 10V6.5a2.5 2.5 0 0 1 5 0V10",
      "M15 14h5l-5 6h5",
    ],
    stroke: true,
    strokeWidth: 1,
  },
  ArrowUp: {
    paths: ["m5 12 7-7 7 7", "M12 19V5"],
    stroke: true,
  },
  ArrowRight: {
    paths: ["M5 12h14", "m12 5 7 7-7 7"],
    stroke: true,
  },
  ArrowDown: {
    paths: ["M12 5v14", "m19 12-7 7-7-7"],
    stroke: true,
  },
  // ArrowUpRight
  ArrowAngleUp: {
    paths: ["M7 7h10v10", "M7 17 17 7"],
    stroke: true,
  },
  // ArrowDownRight
  ArrowAngleDown: {
    paths: ["m7 7 10 10", "M17 7v10H7"],
    stroke: true,
  },
  // ChevronUp / ChevronDown (stroke)
  TriangleUp: {
    paths: ["m18 15-6-6-6 6"],
    stroke: true,
    strokeWidth: 2,
  },
  TriangleDown: {
    paths: ["m6 9 6 6 6-6"],
    stroke: true,
    strokeWidth: 2,
  },
  // Filled triangles
  TriangleUpFilled: {
    paths: [
      "M13.73 4a2 2 0 0 0-3.46 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z",
    ],
    fill: true,
  },
  TriangleDownFilled: {
    paths: [
      "M13.73 4a2 2 0 0 0-3.46 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z",
    ],
    fill: true,
    flipY: true,
  },
  // Minus with thick stroke
  FlatRectangle: {
    paths: ["M5 12h14"],
    stroke: true,
    strokeWidth: 3,
  },
  // Circle (filled) — converted from <circle cx="12" cy="12" r="10"/>
  Circle: {
    paths: ["M2 12a10 10 0 1 0 20 0a10 10 0 1 0-20 0"],
    fill: true,
  },
  // Diamond (filled)
  Rhombus: {
    paths: [
      "M2.7 10.3a2.41 2.41 0 0 0 0 3.41l7.59 7.59a2.41 2.41 0 0 0 3.41 0l7.59-7.59a2.41 2.41 0 0 0 0-3.41L13.7 2.71a2.41 2.41 0 0 0-3.41 0Z",
    ],
    fill: true,
  },
  // Flag (filled)
  Flag: {
    paths: [
      "M4 22V4a1 1 0 0 1 .4-.8A6 6 0 0 1 8 2a8 8 0 0 1 4 1 8 8 0 0 0 4 1 6 6 0 0 0 2.8-.7 1 1 0 0 1 1.2.15 1 1 0 0 1 0 .85V13a1 1 0 0 1-.6.9A6 6 0 0 1 16 14a8 8 0 0 1-4-1 8 8 0 0 0-4-1 6 6 0 0 0-4 1.4",
    ],
    fill: true,
    stroke: true,
  },
  // Checkmark
  Check: {
    paths: ["M20 6 9 17l-5-5"],
    stroke: true,
    strokeWidth: 2,
  },
  // X mark
  Cross: {
    paths: ["M18 6 6 18", "m6 6 12 12"],
    stroke: true,
    strokeWidth: 2,
  },
  // CircleAlert: circle + exclamation
  Exclamation: {
    paths: ["M2 12a10 10 0 1 0 20 0a10 10 0 1 0-20 0", "M12 8v4", "M12 16h.01"],
    stroke: true,
  },
  Heart: {
    paths: [
      "M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5",
    ],
    fill: true,
  },
  ThumbsUp: {
    paths: [
      "M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88Z",
      "M7 10v12",
    ],
    stroke: true,
  },
  ThumbsDown: {
    paths: [
      "M9 18.12 10 14H4.17a2 2 0 0 1-1.92-2.56l2.33-8A2 2 0 0 1 6.5 2H20a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.76a2 2 0 0 0-1.79 1.11L12 22a3.13 3.13 0 0 1-3-3.88Z",
      "M17 14V2",
    ],
    stroke: true,
  },
  Star: {
    paths: [
      "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z",
    ],
    stroke: false,
  },
};

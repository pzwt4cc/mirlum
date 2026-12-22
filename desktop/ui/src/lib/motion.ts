import type { TransitionConfig } from "svelte/transition";

export function easeOutExpo(t: number): number {
  return t === 1 ? 1 : 1 - Math.pow(2, -10 * t);
}

export function motionDuration(ms: number): number {
  if (
    typeof window !== "undefined" &&
    window.matchMedia?.("(prefers-reduced-motion: reduce)").matches
  ) {
    return 0;
  }
  return ms;
}

export interface PopoverParams {
  x?: number;
  y?: number;
  startScale?: number;
  duration?: number;
}

export function popover(
  node: Element,
  { x = 0, y = -8, startScale = 0.95, duration = 180 }: PopoverParams = {},
): TransitionConfig {
  const style = getComputedStyle(node);
  const targetOpacity = Number(style.opacity) || 1;
  const baseTransform = style.transform === "none" ? "" : style.transform;
  const d = motionDuration(duration);
  return {
    duration: d,
    easing: easeOutExpo,
    css: (t) => {
      const inv = 1 - t;
      const scale = startScale + (1 - startScale) * t;
      const tx = x * inv;
      const ty = y * inv;
      return `opacity: ${t * targetOpacity}; transform: ${baseTransform} translate3d(${tx}px, ${ty}px, 0) scale(${scale});`;
    },
  };
}

export function pinForOutro(node: HTMLElement): void {
  const rect = node.getBoundingClientRect();
  node.style.position = "fixed";
  node.style.top = `${rect.top}px`;
  node.style.left = `${rect.left}px`;
  node.style.width = `${rect.width}px`;
  node.style.height = `${rect.height}px`;
  node.style.zIndex = "5";
  node.style.pointerEvents = "none";
}

export function unpinForIntro(node: HTMLElement): void {
  node.style.position = "";
  node.style.top = "";
  node.style.left = "";
  node.style.width = "";
  node.style.height = "";
  node.style.zIndex = "";
  node.style.pointerEvents = "";
}

export interface OverlayHold {
  hold: () => void;
  release: (ms: number) => void;
  now: () => void;
  cancel: () => void;
}

export function createOverlayHold(onRelease: () => void): OverlayHold {
  let timer: ReturnType<typeof setTimeout> | null = null;
  const cancel = () => {
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
  };
  const now = () => {
    cancel();
    onRelease();
  };
  return {
    hold: cancel,
    release: (ms: number) => {
      cancel();
      const wait = motionDuration(ms);
      if (wait === 0) {
        onRelease();
        return;
      }
      timer = setTimeout(() => {
        timer = null;
        onRelease();
      }, wait + 40);
    },
    now,
    cancel,
  };
}

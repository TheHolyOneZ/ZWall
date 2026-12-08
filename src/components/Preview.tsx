import type { MotionValue } from "motion/react";
import { motion, motionValue, useTransform } from "motion/react";
import { useEffect, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { useStore } from "../lib/store";
import type { Look, Params } from "../lib/types";

export function LookLayer({ path, children }: { path: string; children: ReactNode }) {
  const params = useStore((s) => s.engine?.params?.[path]);
  const accent = useStore((s) => s.engine?.accent ?? "#b35cff");
  const filters: string[] = [];
  if (params?.tint === "mono") filters.push("grayscale(1)");
  if (params && params.intensity !== 1) filters.push(`brightness(${(0.55 + 0.45 * params.intensity).toFixed(2)})`);
  return (
    <div className="absolute inset-0" style={{ filter: filters.join(" ") || undefined, transition: "filter .26s" }}>
      {children}
      {params?.tint === "accent" && <div className="absolute inset-0 pointer-events-none" style={{ background: accent, mixBlendMode: "color", opacity: 0.8 }} />}
    </div>
  );
}

const DEPTHS = [0.25, 0.6, 1] as const;
const ZERO = motionValue(0);

type Framing = Pick<Params, "zoom" | "pan_x" | "pan_y">;
type Size = { w: number; h: number };

export function frameBox(f: Framing, box: Size, img: Size): CSSProperties {
  const fit = Math.min(box.w / img.w, box.h / img.h);
  const fill = Math.max(box.w / img.w, box.h / img.h);
  const z = Math.min(2, Math.max(0, f.zoom));
  const s = z <= 1 ? fit + (fill - fit) * z : fill * z;
  const over = 1 + 0.12 * Math.min(z, 1);
  const cx = box.w / 2 + ((box.w - img.w * s) * Math.min(1, Math.max(-1, f.pan_x))) / 2;
  const cy = box.h / 2 + ((box.h - img.h * s) * Math.min(1, Math.max(-1, f.pan_y))) / 2;
  const w = img.w * s * over;
  const h = img.h * s * over;
  return { left: cx - w / 2, top: cy - h / 2, width: w, height: h };
}

export function Preview({ look, src, px, py, paused, onLoad, framing }: { look: Look; src?: string | null; px?: MotionValue<number>; py?: MotionValue<number>; paused?: boolean; onLoad?: () => void; framing?: Framing }) {
  if (src) return <Picture src={src} px={px} py={py} paused={paused} onLoad={onLoad} framing={framing} />;
  return (
    <div className={`preview look-${look}${paused ? " is-paused" : ""}`}>
      {DEPTHS.map((d, i) => (
        <Layer key={i} depth={d} index={i} px={px} py={py} />
      ))}
    </div>
  );
}

function Picture({ src, px, py, paused, onLoad, framing }: { src: string; px?: MotionValue<number>; py?: MotionValue<number>; paused?: boolean; onLoad?: () => void; framing?: Framing }) {
  const [loaded, setLoaded] = useState(false);
  const x = useTransform(px ?? ZERO, (v) => v * -10);
  const y = useTransform(py ?? ZERO, (v) => v * -7);
  const holder = useRef<HTMLDivElement>(null);
  const [box, setBox] = useState<Size | null>(null);
  const [img, setImg] = useState<Size | null>(null);
  const framed = !!framing && (framing.zoom !== 1 || framing.pan_x !== 0 || framing.pan_y !== 0);

  useEffect(() => {
    const el = holder.current;
    if (!framed || !el) return;
    const measure = () => setBox({ w: el.clientWidth, h: el.clientHeight });
    measure();
    const watch = new ResizeObserver(measure);
    watch.observe(el);
    return () => watch.disconnect();
  }, [framed]);

  const placed = framed && box && img && box.w > 0 && img.w > 0 ? frameBox(framing, box, img) : undefined;
  return (
    <div ref={holder} className={`preview${paused ? " is-paused" : ""}`} style={placed ? { background: "#000" } : undefined}>
      {!loaded && <div className="absolute inset-0 shimmer" />}
      <motion.img
        src={src}
        alt=""
        draggable={false}
        className="picture"
        style={{ x, y, ...placed }}
        initial={false}
        animate={{ opacity: loaded ? 1 : 0 }}
        transition={{ duration: 0.4 }}
        onLoad={(e) => (setImg({ w: e.currentTarget.naturalWidth, h: e.currentTarget.naturalHeight }), setLoaded(true), onLoad?.())}
      />
    </div>
  );
}

function Layer({ depth, index, px, py }: { depth: number; index: number; px?: MotionValue<number>; py?: MotionValue<number> }) {
  const x = useTransform(px ?? ZERO, (v) => v * 14 * depth);
  const y = useTransform(py ?? ZERO, (v) => v * 10 * depth);
  return <motion.div className={`layer l${index}`} style={{ x, y }} />;
}

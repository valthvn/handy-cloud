import React from "react";
import mascot from "@/assets/branding/handy-cloud-mascot.svg";

interface MascotProps {
  /** Height in px. */
  size: number;
  /** Wave once on arrival, or high-five (re-key it to play again). */
  animation?: "wave" | "slap" | null;
}

// The mascot SVG is tightly cropped around the character (679×736).
const BOX_ASPECT = 679 / 736;

/** Handy Cloud's mascot, optionally animated. */
export const Mascot: React.FC<MascotProps> = ({ size, animation = null }) => (
  <span
    style={{ width: size * BOX_ASPECT, height: size }}
    className={`relative block origin-[50%_90%] rotate-[-8deg] select-none ${animation === "wave" ? "animate-wave" : animation === "slap" ? "animate-slap" : ""}`}
  >
    <img
      src={mascot}
      alt=""
      aria-hidden="true"
      draggable={false}
      className="absolute inset-0 h-full w-full select-none"
    />
  </span>
);

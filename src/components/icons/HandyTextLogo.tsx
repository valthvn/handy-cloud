import wordmark from "@/assets/branding/handy-cloud-wordmark.svg";

interface HandyTextLogoProps {
  width?: number;
  height?: number;
  className?: string;
}

const HandyTextLogo = ({
  width = 120,
  height,
  className = "",
}: HandyTextLogoProps) => (
  <img
    src={wordmark}
    alt="Handy Cloud"
    draggable={false}
    className={`block select-none ${className}`}
    style={height === undefined ? { width } : { width, height }}
  />
);

export default HandyTextLogo;

import React from "react";
import { useTranslation } from "react-i18next";
import { Cloud } from "lucide-react";
import { useSettings } from "@/hooks/useSettings";

interface CloudStatusProps {
  onShowCloud: () => void;
}

const CloudStatus: React.FC<CloudStatusProps> = ({ onShowCloud }) => {
  const { t } = useTranslation();
  const { settings } = useSettings();
  const providerId = settings?.cloud_transcription_provider_id ?? "openai";
  const provider = settings?.cloud_transcription_providers?.find(
    (p) => p.id === providerId,
  );
  const model =
    settings?.cloud_transcription_models?.[providerId] ||
    provider?.default_model ||
    "";
  const apiKey = settings?.cloud_transcription_api_keys?.[providerId] ?? "";
  const configured =
    Boolean(provider) &&
    model.trim().length > 0 &&
    (providerId === "custom" || apiKey.trim().length > 0);
  const label = configured
    ? `${provider?.label ?? "Cloud"} · ${model}`
    : t("cloud.notConfigured");

  return (
    <button
      type="button"
      onClick={onShowCloud}
      className="inline-flex max-w-[320px] cursor-pointer items-center gap-1.5 rounded-md px-1.5 py-0.5 text-start text-ink-2 transition-colors hover:bg-wash hover:text-text focus:outline-none focus-visible:ring-1 focus-visible:ring-logo-primary"
      title={t("cloud.configure")}
    >
      <Cloud className="size-3.5 shrink-0" aria-hidden="true" />
      <span className="truncate">{label}</span>
    </button>
  );
};

export default CloudStatus;

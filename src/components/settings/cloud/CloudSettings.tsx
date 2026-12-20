import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Cloud } from "lucide-react";
import { SettingsGroup } from "@/components/ui/SettingsGroup";
import {
  CloudProviderForm,
  type CloudFormValue,
} from "@/components/cloud/CloudProviderForm";
import { useSettings } from "@/hooks/useSettings";

export const CloudSettings: React.FC = () => {
  const { t } = useTranslation();
  const {
    settings,
    setCloudTranscriptionProvider,
    updateCloudTranscriptionApiKey,
    updateCloudTranscriptionModel,
    updateCloudTranscriptionBaseUrl,
  } = useSettings();

  const selectedId = settings?.cloud_transcription_provider_id ?? "openai";
  const selected =
    settings?.cloud_transcription_providers?.find((p) => p.id === selectedId) ??
    settings?.cloud_transcription_providers?.[0];
  const savedApiKey =
    settings?.cloud_transcription_api_keys?.[selectedId] ?? "";
  const savedModel =
    settings?.cloud_transcription_models?.[selectedId] ||
    selected?.default_model ||
    "";
  const savedBaseUrl = selected?.base_url ?? "";

  const [form, setForm] = useState<CloudFormValue>({
    providerId: selectedId,
    apiKey: savedApiKey,
    model: savedModel,
    baseUrl: savedBaseUrl,
  });

  useEffect(() => {
    setForm({
      providerId: selectedId,
      apiKey: savedApiKey,
      model: savedModel,
      baseUrl: savedBaseUrl,
    });
  }, [selectedId, savedApiKey, savedModel, savedBaseUrl]);

  return (
    <div className="mx-auto w-full max-w-3xl space-y-6">
      <div className="flex items-start gap-3 px-4 pt-2">
        <span className="mt-0.5 grid size-9 shrink-0 place-items-center rounded-lg bg-logo-primary/15 text-logo-primary">
          <Cloud className="size-5" aria-hidden="true" />
        </span>
        <div>
          <h1 className="text-xl font-semibold">{t("settings.cloud.title")}</h1>
          <p className="mt-1 text-sm text-ink-3">
            {t("settings.cloud.description")}
          </p>
        </div>
      </div>

      <SettingsGroup title={t("settings.cloud.connection")}>
        <div className="p-4">
          <CloudProviderForm
            value={form}
            onChange={(patch) => {
              setForm((current) => ({ ...current, ...patch }));
              if (patch.providerId) {
                void setCloudTranscriptionProvider(patch.providerId);
              }
            }}
            onApiKeyBlur={(apiKey) =>
              void updateCloudTranscriptionApiKey(form.providerId, apiKey)
            }
            onModelChange={(model) =>
              void updateCloudTranscriptionModel(form.providerId, model)
            }
            onBaseUrlBlur={(baseUrl) =>
              void updateCloudTranscriptionBaseUrl(form.providerId, baseUrl)
            }
          />
        </div>
      </SettingsGroup>

      <p className="px-4 text-xs leading-relaxed text-ink-3">
        {t("settings.cloud.privacyNote")}
      </p>
    </div>
  );
};

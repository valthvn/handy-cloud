import React, { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Cloud } from "lucide-react";
import { Button } from "../../ui/Button";
import {
  CloudProviderForm,
  type CloudFormValue,
} from "../../cloud/CloudProviderForm";
import { OnboardingShell, ScreenHeader } from "../OnboardingShell";
import { useOnboardingStore } from "../onboardingStore";
import { useSettings } from "@/hooks/useSettings";

interface ProviderProps {
  progress: { index: number; count: number };
  onBack?: () => void;
  onContinue: () => void;
}

/** Screen 3: choose the cloud speech-to-text provider and paste its API key. */
export const Provider: React.FC<ProviderProps> = ({
  progress,
  onBack,
  onContinue,
}) => {
  const { t } = useTranslation();
  const { preview } = useOnboardingStore();
  const {
    settings,
    setCloudTranscriptionProvider,
    updateCloudTranscriptionApiKey,
    updateCloudTranscriptionModel,
    updateCloudTranscriptionBaseUrl,
  } = useSettings();

  const providers = settings?.cloud_transcription_providers ?? [];
  const initialId =
    settings?.cloud_transcription_provider_id || providers[0]?.id || "openai";
  const provider = providers.find((p) => p.id === initialId);
  const [form, setForm] = useState<CloudFormValue>({
    providerId: initialId,
    apiKey: settings?.cloud_transcription_api_keys?.[initialId] ?? "",
    model:
      settings?.cloud_transcription_models?.[initialId] ||
      provider?.default_model ||
      "",
    baseUrl: provider?.base_url ?? "",
  });
  const [saving, setSaving] = useState(false);

  const selected = providers.find((p) => p.id === form.providerId);
  const ready =
    Boolean(selected) &&
    form.model.trim().length > 0 &&
    form.baseUrl.trim().length > 0 &&
    (form.providerId === "custom" || form.apiKey.trim().length > 0);

  useEffect(() => {
    if (!settings?.cloud_transcription_providers?.length) return;
    const savedId = settings.cloud_transcription_provider_id || "openai";
    const savedProvider = settings.cloud_transcription_providers.find(
      (p) => p.id === savedId,
    );
    setForm({
      providerId: savedId,
      apiKey: settings.cloud_transcription_api_keys?.[savedId] ?? "",
      model:
        settings.cloud_transcription_models?.[savedId] ||
        savedProvider?.default_model ||
        "",
      baseUrl: savedProvider?.base_url ?? "",
    });
  }, [
    settings?.cloud_transcription_provider_id,
    settings?.cloud_transcription_providers,
  ]);

  const continueWith = async () => {
    if (!ready) return;
    if (preview) {
      onContinue();
      return;
    }
    setSaving(true);
    try {
      await setCloudTranscriptionProvider(form.providerId);
      await updateCloudTranscriptionApiKey(form.providerId, form.apiKey);
      await updateCloudTranscriptionModel(form.providerId, form.model);
      if (selected?.allow_base_url_edit) {
        await updateCloudTranscriptionBaseUrl(form.providerId, form.baseUrl);
      }
      onContinue();
    } finally {
      setSaving(false);
    }
  };

  return (
    <OnboardingShell
      progress={progress}
      onBack={onBack}
      primary={
        <Button
          variant="primary"
          size="lg"
          disabled={!ready || saving}
          onClick={() => void continueWith()}
        >
          {t("onboarding.shell.continue")}
        </Button>
      }
    >
      <div className="mx-auto flex h-full min-h-0 w-full max-w-xl flex-col px-gutter pt-[6px]">
        <div className="mb-3 flex justify-center">
          <span className="grid size-12 place-items-center rounded-2xl bg-logo-primary/15 text-logo-primary">
            <Cloud className="size-6" aria-hidden="true" />
          </span>
        </div>
        <ScreenHeader
          title={t("onboarding.provider.title")}
          sub={t("onboarding.provider.subtitle")}
        />
        <div className="mt-6 rounded-panel border-[1.5px] border-line-strong bg-background p-5">
          <CloudProviderForm
            value={form}
            onChange={(patch) =>
              setForm((current) => ({ ...current, ...patch }))
            }
            disabled={saving}
          />
        </div>
        <p className="mt-3 text-center text-xs text-ink-3">
          {t("onboarding.provider.hint")}
        </p>
      </div>
    </OnboardingShell>
  );
};

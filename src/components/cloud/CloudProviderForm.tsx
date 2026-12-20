import React, { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { ExternalLink } from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useSettings } from "@/hooks/useSettings";
import { Dropdown, type DropdownOption } from "@/components/ui/Dropdown";
import { Input } from "@/components/ui/Input";
import { Select } from "@/components/ui/Select";

export interface CloudFormValue {
  providerId: string;
  apiKey: string;
  model: string;
  baseUrl: string;
}

interface CloudProviderFormProps {
  value: CloudFormValue;
  onChange: (patch: Partial<CloudFormValue>) => void;
  onApiKeyBlur?: (apiKey: string) => void;
  onModelChange?: (model: string) => void;
  onBaseUrlBlur?: (baseUrl: string) => void;
  disabled?: boolean;
}

export const CloudProviderForm: React.FC<CloudProviderFormProps> = ({
  value,
  onChange,
  onApiKeyBlur,
  onModelChange,
  onBaseUrlBlur,
  disabled = false,
}) => {
  const { t } = useTranslation();
  const { settings, isUpdating } = useSettings();
  const providers = settings?.cloud_transcription_providers ?? [];
  const selected = providers.find((p) => p.id === value.providerId);

  const providerOptions = useMemo<DropdownOption[]>(
    () =>
      providers.map((provider) => ({
        value: provider.id,
        label: provider.label,
      })),
    [providers],
  );

  const selectProvider = (providerId: string) => {
    const provider = providers.find((p) => p.id === providerId);
    if (!provider) return;
    onChange({
      providerId,
      apiKey: settings?.cloud_transcription_api_keys?.[providerId] ?? "",
      model:
        settings?.cloud_transcription_models?.[providerId] ||
        provider.default_model,
      baseUrl: provider.base_url,
    });
  };

  const modelOptions = (selected?.models ?? []).map((model) => ({
    value: model,
    label: model,
  }));
  const apiKeyUpdating = isUpdating(
    `cloud_transcription_api_key:${value.providerId}`,
  );
  const modelUpdating = isUpdating(
    `cloud_transcription_model:${value.providerId}`,
  );
  const baseUrlUpdating = isUpdating(
    `cloud_transcription_base_url:${value.providerId}`,
  );

  return (
    <div className="w-full space-y-4 text-start">
      <div className="space-y-1.5">
        <label className="text-sm font-medium text-text">
          {t("cloud.provider")}
        </label>
        <Dropdown
          options={providerOptions}
          selectedValue={value.providerId}
          onSelect={selectProvider}
          disabled={disabled}
          className="w-full"
          placeholder={t("cloud.providerPlaceholder")}
        />
      </div>

      <div className="space-y-1.5">
        <div className="flex items-center justify-between gap-3">
          <label
            htmlFor="cloud-api-key"
            className="text-sm font-medium text-text"
          >
            {t("cloud.apiKey")}
          </label>
          {selected?.api_key_url && (
            <button
              type="button"
              onClick={() => openUrl(selected.api_key_url!)}
              className="inline-flex cursor-pointer items-center gap-1 text-xs font-medium text-logo-primary hover:underline"
            >
              {t("cloud.getApiKey", { provider: selected.label })}
              <ExternalLink className="size-3" aria-hidden="true" />
            </button>
          )}
        </div>
        <Input
          id="cloud-api-key"
          type="password"
          autoComplete="off"
          spellCheck={false}
          value={value.apiKey}
          onChange={(event) => onChange({ apiKey: event.target.value })}
          onBlur={() => onApiKeyBlur?.(value.apiKey)}
          onKeyDown={(event) => {
            if (event.key === "Enter") event.currentTarget.blur();
          }}
          placeholder={t("cloud.apiKeyPlaceholder")}
          disabled={disabled || apiKeyUpdating}
          className="w-full"
        />
        <p className="text-xs text-ink-3">{t("cloud.apiKeyNote")}</p>
      </div>

      <div className="space-y-1.5">
        <label className="text-sm font-medium text-text">
          {t("cloud.model")}
        </label>
        {selected?.allow_model_edit ? (
          <Select
            value={value.model || null}
            options={modelOptions}
            onChange={(model) => {
              const next = model ?? "";
              onChange({ model: next });
              onModelChange?.(next);
            }}
            disabled={disabled || modelUpdating}
            isClearable={false}
            isCreatable
            onCreateOption={(model) => {
              onChange({ model });
              onModelChange?.(model);
            }}
            formatCreateLabel={(input) => input}
            placeholder={t("cloud.modelPlaceholder")}
            className="w-full"
          />
        ) : (
          <Select
            value={value.model || null}
            options={modelOptions}
            onChange={(model) => {
              const next = model ?? "";
              onChange({ model: next });
              onModelChange?.(next);
            }}
            disabled={disabled || modelUpdating}
            isClearable={false}
            placeholder={t("cloud.modelPlaceholder")}
            className="w-full"
          />
        )}
      </div>

      {selected?.allow_base_url_edit && (
        <div className="space-y-1.5">
          <label
            htmlFor="cloud-base-url"
            className="text-sm font-medium text-text"
          >
            {t("cloud.baseUrl")}
          </label>
          <Input
            id="cloud-base-url"
            type="url"
            spellCheck={false}
            value={value.baseUrl}
            onChange={(event) => onChange({ baseUrl: event.target.value })}
            onBlur={() => onBaseUrlBlur?.(value.baseUrl)}
            onKeyDown={(event) => {
              if (event.key === "Enter") event.currentTarget.blur();
            }}
            placeholder={t("cloud.baseUrlPlaceholder")}
            disabled={disabled || baseUrlUpdating}
            className="w-full"
          />
          <p className="text-xs text-ink-3">{t("cloud.baseUrlNote")}</p>
        </div>
      )}
    </div>
  );
};

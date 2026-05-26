import { Link } from "react-router-dom";
import type { ConfidentialVmSpec } from "@/types";

interface Props {
  value: ConfidentialVmSpec | undefined;
  onChange: (value: ConfidentialVmSpec | undefined) => void;
}

const defaultSpec = (): ConfidentialVmSpec => ({
  enabled: true,
  tee: "sev-snp",
  attestation: { required: true, policy: "strict" },
  isolation: { vtpm: true, encryptedState: true, debugAllowed: false },
  secrets: { releasePolicy: "attest-gated", provider: "vault" },
});

export default function ConfidentialVmOptions({ value, onChange }: Props) {
  const enabled = value?.enabled ?? false;

  return (
    <div className="rounded-lg border border-amber-500/30 bg-amber-500/5 p-4 space-y-4">
      <label className="flex items-center gap-3 cursor-pointer">
        <input
          type="checkbox"
          checked={enabled}
          onChange={(e) => {
            if (e.target.checked) {
              onChange(defaultSpec());
            } else {
              onChange(undefined);
            }
          }}
          className="rounded border-primary-700/40"
        />
        <span className="text-sm font-medium text-amber-200">
          Confidential VM (SEV-SNP / TDX)
        </span>
      </label>
      {enabled && value && (
        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4 pl-6">
          <div>
            <label className="block text-xs text-slate-400 mb-1">TEE</label>
            <select
              value={value.tee ?? "sev-snp"}
              onChange={(e) =>
                onChange({
                  ...value,
                  tee: e.target.value as ConfidentialVmSpec["tee"],
                })
              }
              className="w-full px-3 py-2 bg-surface-50 border border-primary-700/20 rounded text-white text-sm"
            >
              <option value="sev-snp">AMD SEV-SNP</option>
              <option value="sev-es">AMD SEV-ES</option>
              <option value="sev">AMD SEV</option>
              <option value="tdx">Intel TDX</option>
            </select>
          </div>
          <div className="flex items-end">
            <label className="flex items-center gap-2 text-sm text-slate-300">
              <input
                type="checkbox"
                checked={value.attestation?.required ?? true}
                onChange={(e) =>
                  onChange({
                    ...value,
                    attestation: {
                      ...value.attestation,
                      required: e.target.checked,
                      policy: value.attestation?.policy ?? "strict",
                    },
                  })
                }
              />
              Require attestation before secrets
            </label>
          </div>
          <label className="flex items-center gap-2 text-sm text-slate-300">
            <input
              type="checkbox"
              checked={value.isolation?.vtpm ?? true}
              onChange={(e) =>
                onChange({
                  ...value,
                  isolation: {
                    ...value.isolation,
                    vtpm: e.target.checked,
                    encryptedState: value.isolation?.encryptedState ?? true,
                    debugAllowed: value.isolation?.debugAllowed ?? false,
                  },
                })
              }
            />
            vTPM
          </label>
          <label className="flex items-center gap-2 text-sm text-slate-300">
            <input
              type="checkbox"
              checked={value.isolation?.encryptedState ?? true}
              onChange={(e) =>
                onChange({
                  ...value,
                  isolation: {
                    ...value.isolation,
                    encryptedState: e.target.checked,
                    vtpm: value.isolation?.vtpm ?? true,
                    debugAllowed: value.isolation?.debugAllowed ?? false,
                  },
                })
              }
            />
            Encrypted guest state
          </label>
        </div>
      )}
      {enabled && value?.attestation?.required && (
        <p className="text-xs text-amber-200/80 pl-6 border-l-2 border-amber-500/30 ml-2">
          Attestation is required — review fleet policy on the{" "}
          <Link to="/confidential" className="text-primary-400 hover:underline">
            Confidential hub
          </Link>
          . Run unified preflight via{" "}
          <code className="text-slate-400">POST /confidential/preflight</code>.
        </p>
      )}
      <p className="text-xs text-slate-500 pl-6">
        Applies KubeVirt launchSecurity, firmware, and TEE node selectors. Pair with Aether
        for fleet placement and policy.
      </p>
    </div>
  );
}

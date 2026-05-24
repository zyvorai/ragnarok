import { useTranslation } from "react-i18next";

export function LoginLdapHint({ visible }: { visible: boolean }) {
  const { t } = useTranslation();
  if (!visible) return null;
  return (
    <p className="text-xs text-slate-500 mb-4 leading-relaxed text-center lg:text-left">{t("login.ldapHint")}</p>
  );
}

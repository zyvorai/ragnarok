// Copyright (c) 2026 ZyvorAI Labs Private Limited. All rights reserved.
// Proprietary software — see LICENSE in the repository root.
// https://zyvor.dev · info@zyvor.dev

import PageHeader from "@/components/PageHeader";
import EditorialPage from "@/components/editorial/EditorialPage";
import SectionCard from "@/components/ui/SectionCard";
import LdapSettingsPanel from "@/components/LdapSettingsPanel";
import OidcSettingsPanel from "@/components/OidcSettingsPanel";
import SessionsPanel from "@/components/settings/SessionsPanel";
import MfaPanel from "@/components/settings/MfaPanel";
import SecuritySettingsPanel from "@/components/settings/SecuritySettingsPanel";
import { ZyvorLicenseSettingsSection } from "@/components/ZyvorLicenseHelp";
import { usePermissions } from "@/hooks/usePermissions";

export default function Settings() {
  const { canManageSettings } = usePermissions();
  return (
    <EditorialPage>
      <PageHeader title="Settings" subtitle="Your account and how people sign in." />
      <SectionCard title="Multi-factor authentication">
        <MfaPanel />
      </SectionCard>
      <SectionCard title="Active sessions">
        <SessionsPanel />
      </SectionCard>
      {canManageSettings && (
        <>
          <SectionCard title="Organization security">
            <SecuritySettingsPanel />
          </SectionCard>
          <SectionCard title="OpenID Connect (OIDC)">
            <OidcSettingsPanel />
          </SectionCard>
          <SectionCard title="LDAP directory">
            <LdapSettingsPanel />
          </SectionCard>
        </>
      )}
      <div className="ed-wrap py-6">
        <ZyvorLicenseSettingsSection />
      </div>
    </EditorialPage>
  );
}

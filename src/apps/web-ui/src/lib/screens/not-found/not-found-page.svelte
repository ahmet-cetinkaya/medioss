<!--
  @component
  The page for an unknown address (served by the server with status 404). It
  uses the unauthenticated layout, so it reads the same signed in or out, and
  offers the way back Home.
-->
<script lang="ts">
  import UnauthenticatedLayout from "$lib/components/shell/unauthenticated-layout.svelte";
  import { Button } from "$lib/components/ui/button/index.js";
  import {
    actionMessages,
    screenTitleMessages,
  } from "$lib/i18n/common.messages";
  import { t } from "$lib/i18n/locale.svelte";
  import { ROUTES } from "$lib/navigation/routes";
  import { notFoundMessages as m } from "./not-found.messages";
</script>

<UnauthenticatedLayout title={screenTitleMessages.notFound}>
  <p class="text-body-md text-ink-body">{t(m.text)}</p>
  <div>
    <Button href={ROUTES.home.path}>{t(actionMessages.backToHome)}</Button>
  </div>
</UnauthenticatedLayout>

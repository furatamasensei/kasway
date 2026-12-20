import { createSSRApp, h, type DefineComponent } from "vue";
import { createInertiaApp } from "@inertiajs/vue3";
import createServer from "@inertiajs/vue3/server";
import { renderToString } from "@vue/server-renderer";

const pages = import.meta.glob<DefineComponent>("./pages/**/*.vue", { eager: true });

function escapeAttr(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll('"', "&quot;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}

createServer(async (page) => {
  const resolved = pages[`./pages/${page.component}.vue`];
  if (!resolved) {
    throw new Error(`Inertia SSR page not found: ${page.component}`);
  }

  let head: string[] = [];
  let ssrApp: ReturnType<typeof createSSRApp> | null = null;

  await createInertiaApp({
    page,
    title: (title) => (title ? `${title} — Kasway` : "Kasway — Commerce payments on Kaspa"),
    resolve: () => resolved,
    setup({ App, props, plugin }) {
      const orig = props.onHeadUpdate;
      const app = createSSRApp({
        render: () =>
          h(App, {
            ...props,
            onHeadUpdate: (elements: string[]) => {
              head = elements;
              orig?.(elements);
            },
          }),
      }).use(plugin);
      ssrApp = app;
      return app;
    },
  });

  const renderedHtml = ssrApp ? await renderToString(ssrApp) : "";
  return {
    head,
    body: `<div id="app" data-page="${escapeAttr(JSON.stringify(page))}">${renderedHtml}</div>`,
  };
});

<template>
  <section class="max-w-7xl mx-auto border-x border-y">
    <div class="flex flex-col md:flex-row items-start md:items-center justify-between gap-6 px-4 md:px-8 py-12">
      <div class="text-2xl md:text-3xl leading-snug max-w-xl text-foreground">
        <slot />
      </div>
      <div class="flex flex-wrap items-center gap-3 shrink-0">
        <slot name="actions" />
      </div>
    </div>
  </section>
</template>

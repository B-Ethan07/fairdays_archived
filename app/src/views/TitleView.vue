<script setup lang="ts">
import { useI18n } from 'vue-i18n'

const { t } = useI18n()
</script>

<template>
    <main>
        <h1>{{ t('lore.title') }}</h1>
        <RouterLink to="/play">→</RouterLink>
    </main>
</template>
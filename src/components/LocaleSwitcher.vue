<script setup lang="ts">
import { useI18n } from "vue-i18n";

const { locale } = useI18n();

function toggle() {
    locale.value = locale.value === "en" ? "fr" : "en";
}
</script>

<template>
    <button type="button" @click="toggle">{{ locale === "en" ? "FR" : "EN" }}</button>
</template>
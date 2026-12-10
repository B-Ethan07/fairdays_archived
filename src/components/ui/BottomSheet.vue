<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";

const props = withDefaults(
    defineProps<{ modelValue: boolean; dismissible?: boolean; title?: string }>(),
    { dismissible: true, title: undefined },
);
const emit = defineEmits<{ "update:modelValue": [open: boolean] }>();

const { t } = useI18n();
const dialog = ref<HTMLDialogElement | null>(null);

/** Aligne l'état du <dialog> sur `modelValue`, qui est la seule source de vérité. */
function sync() {
    const el = dialog.value;
    if (!el) return;
    if (props.modelValue && !el.open) el.showModal();
    else if (!props.modelValue && el.open) el.close();
}

watch(() => props.modelValue, sync);
onMounted(sync);

/** Échap. */
function onCancel(event: Event) {
    if (!props.dismissible) event.preventDefault();
}

/** Fermeture venue du navigateur. Non fermable : on rouvre tant que `modelValue` est vrai. */
function onClose() {
    if (!props.modelValue) return;
    if (props.dismissible) emit("update:modelValue", false);
    else sync();
}

/** Clic sur le fond : le <dialog> lui-même est la cible (le contenu est dans .body). */
function onBackdrop() {
    if (props.dismissible) emit("update:modelValue", false);
}
</script>

<template>
    <dialog ref="dialog" class="sheet" @cancel="onCancel" @close="onClose" @click.self="onBackdrop">
        <div class="body">
            <h3 v-if="title">{{ title }}</h3>
            <slot />
            <button v-if="dismissible" type="button" @click="emit('update:modelValue', false)">
                {{ t("ui.close") }}
            </button>
        </div>
    </dialog>
</template>

<style scoped>
.sheet {
    padding: 0;
    width: min(28rem, 90vw);
    max-width: none;
    color: var(--text);
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: var(--radius);
}

.sheet::backdrop {
    background: rgb(0 0 0 / 0.6);
}

.body {
    display: grid;
    gap: 0.75rem;
    padding: var(--space);
    max-height: 85dvh;
    overflow-y: auto;
}

/* Mobile : tiroir ancré en bas, au-dessus de la zone sûre iOS. */
@media (max-width: 40rem) {
    .sheet {
        width: 100%;
        margin: auto 0 0;
        border-radius: var(--radius) var(--radius) 0 0;
    }

    .body {
        padding-bottom: calc(var(--space) + env(safe-area-inset-bottom));
    }
}
</style>
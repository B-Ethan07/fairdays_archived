import { computed, onBeforeUnmount, ref } from "vue";
import type { YearOptions } from "../engine";
import { useGameStore } from "../stores/game";

export const SPEEDS = [1, 2, 4, 8, 16] as const;
export type Speed = (typeof SPEEDS)[number];

/** Durée d'une année à la vitesse 1×. */
const BASE_YEAR_MS = 3000;
/** Évite une rafale d'années quand l'onglet revient au premier plan. */
const MAX_FRAME_MS = 250;
const MAX_SPEED: Speed = 16;

/** Lecture automatique des années. S'arrête sur un choix en attente ou à la mort. */
export function usePlayback() {
  const store = useGameStore();

  const playing = ref(false);
  const speed = ref<Speed>(1);
  /** Avancement de l'année en cours, de 0 à 1. */
  const progress = ref(0);
  /** « Prochaine décision » : vitesse maximale jusqu'au prochain blocage. */
  const untilDecision = ref(false);

  let frameId = 0;
  let lastTime = 0;

  const blocked = computed(() => store.over || store.pendingDef !== undefined);
  const effectiveSpeed = computed(() =>
    untilDecision.value ? MAX_SPEED : speed.value,
  );

  function frame(now: number) {
    if (!playing.value) return;
    const elapsed = Math.min(now - lastTime, MAX_FRAME_MS);
    lastTime = now;
    progress.value += elapsed / (BASE_YEAR_MS / effectiveSpeed.value);

    while (progress.value >= 1 && !blocked.value) {
      progress.value -= 1;
      store.advance();
    }

    if (blocked.value) {
      stop();
      return;
    }
    frameId = requestAnimationFrame(frame);
  }

  function play() {
    if (playing.value || blocked.value) return;
    playing.value = true;
    lastTime = performance.now();
    frameId = requestAnimationFrame(frame);
  }

  /** Met en pause en gardant l'avancement de l'année. */
  function pause() {
    playing.value = false;
    untilDecision.value = false;
    cancelAnimationFrame(frameId);
  }

  /** Pause + remise à zéro de la barre. */
  function stop() {
    pause();
    progress.value = 0;
  }

  const toggle = () => (playing.value ? pause() : play());

  function skipToDecision() {
    untilDecision.value = true;
    play();
  }

  /** Une année jouée à la main (panneau d'actions) : coupe la lecture. */
  function manualAdvance(options: YearOptions) {
    stop();
    store.advance(options);
  }

  onBeforeUnmount(() => cancelAnimationFrame(frameId));

  return {
    playing,
    speed,
    progress,
    blocked,
    toggle,
    skipToDecision,
    manualAdvance,
    setSpeed: (s: Speed) => (speed.value = s),
  };
}

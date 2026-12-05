import { createRouter, createWebHistory } from "vue-router";

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: "/",
      name: "title",
      component: () => import("../views/TitleView.vue"),
    },
    {
      path: "/play",
      name: "play",
      component: () => import("../views/GameView.vue"),
    },
    { path: "/:pathMatch(.*)*", redirect: "/" },
  ],
});

export default router;

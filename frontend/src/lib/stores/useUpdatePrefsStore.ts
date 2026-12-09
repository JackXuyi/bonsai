// 更新偏好（plan-app-updater/v1）：启动自动检查默认关。
import { create } from "zustand";
import { persist } from "zustand/middleware";

interface UpdatePrefsState {
  /** 启动后静默检查一次；有更新仅通知，不自动安装。默认关。 */
  autoCheckOnLaunch: boolean;
  setAutoCheckOnLaunch: (on: boolean) => void;
}

export const useUpdatePrefsStore = create<UpdatePrefsState>()(
  persist(
    (set) => ({
      autoCheckOnLaunch: false,
      setAutoCheckOnLaunch: (autoCheckOnLaunch) => set({ autoCheckOnLaunch }),
    }),
    {
      name: "bonsai-update-prefs",
      partialize: (s) => ({ autoCheckOnLaunch: s.autoCheckOnLaunch }),
    },
  ),
);

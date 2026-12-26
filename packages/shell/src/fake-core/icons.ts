// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 Croft contributors

/** Icons for the demo sprouts: Graft has art and a mark, the others only their initial. */
export function fakeIcons(name: string): { icon: string | null; iconArt: string | null } {
  if (name !== "Graft") return { icon: null, iconArt: null };
  return {
    icon: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/></svg>',
    iconArt:
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><rect width="512" height="512" fill="#98c379"/><circle cx="256" cy="256" r="150" fill="#fff"/></svg>',
  };
}

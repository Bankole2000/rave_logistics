// Compiled after `vite build` (just ui build) against the built package, the way a client app
// sees it: `@rave/ui` resolves through package.json "exports" to dist/index.d.ts. If the
// published types break, this file stops compiling.
import { AppShell, StatusBadge, UiButton, UiCard, statusLabels, type Status, type UiButtonVariant } from '@rave/ui';
import type { ComponentProps } from 'vue-component-type-helpers';

const variant: UiButtonVariant = 'secondary';
const buttonProps: ComponentProps<typeof UiButton> = { variant, disabled: false };
const badgeProps: ComponentProps<typeof StatusBadge> = { status: 'ok' satisfies Status };
const shellProps: ComponentProps<typeof AppShell> = { title: 'Rave' };
const cardProps: ComponentProps<typeof UiCard> = { title: 'Health' };
const label: string = statusLabels.unavailable;

// @ts-expect-error: 'danger' is not a UiButton variant
const wrongVariant: ComponentProps<typeof UiButton> = { variant: 'danger' };

export { badgeProps, buttonProps, cardProps, label, shellProps, wrongVariant };

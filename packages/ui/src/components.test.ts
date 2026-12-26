import { describe, expect, it } from 'vitest';
import { mount } from '@vue/test-utils';
import { AppShell, StatusBadge, UiButton, UiCard, statusLabels } from './index';

describe('UiButton', () => {
  it('renders the primary variant as a plain button by default', () => {
    const wrapper = mount(UiButton, { slots: { default: 'Save' } });
    const button = wrapper.get('button');
    expect(button.text()).toBe('Save');
    expect(button.attributes('type')).toBe('button');
    expect(button.classes()).toContain('rave-button--primary');
  });

  it('renders the secondary variant and the given type', () => {
    const wrapper = mount(UiButton, { props: { variant: 'secondary', type: 'submit' } });
    expect(wrapper.get('button').classes()).toContain('rave-button--secondary');
    expect(wrapper.get('button').attributes('type')).toBe('submit');
  });

  it('emits click when enabled', async () => {
    const wrapper = mount(UiButton);
    await wrapper.get('button').trigger('click');
    expect(wrapper.emitted('click')).toHaveLength(1);
  });

  it('does not emit click when disabled', async () => {
    const wrapper = mount(UiButton, { props: { disabled: true } });
    expect(wrapper.get('button').attributes('disabled')).toBeDefined();
    await wrapper.get('button').trigger('click');
    expect(wrapper.emitted('click')).toBeUndefined();
  });
});

describe('UiCard', () => {
  it('renders the title, body and footer', () => {
    const wrapper = mount(UiCard, {
      props: { title: 'Health' },
      slots: { default: 'Body text', footer: 'Footer text' },
    });
    expect(wrapper.get('h2').text()).toBe('Health');
    expect(wrapper.get('.rave-card__body').text()).toBe('Body text');
    expect(wrapper.get('footer').text()).toBe('Footer text');
  });

  it('renders without header or footer when none is given', () => {
    const wrapper = mount(UiCard, { slots: { default: 'Only body' } });
    expect(wrapper.find('header').exists()).toBe(false);
    expect(wrapper.find('footer').exists()).toBe(false);
  });

  it('lets the header slot replace the title', () => {
    const wrapper = mount(UiCard, { props: { title: 'Ignored' }, slots: { header: '<h3>Custom</h3>' } });
    expect(wrapper.find('h2').exists()).toBe(false);
    expect(wrapper.get('h3').text()).toBe('Custom');
  });
});

describe('StatusBadge', () => {
  it.each([
    ['ok', 'OK'],
    ['unavailable', 'Unavailable'],
    ['unknown', 'Unknown'],
  ] as const)('shows the %s status with the label %s', (status, label) => {
    const wrapper = mount(StatusBadge, { props: { status } });
    const badge = wrapper.get('[role="status"]');
    expect(badge.text()).toBe(label);
    expect(badge.attributes('data-status')).toBe(status);
    expect(badge.classes()).toContain(`rave-status--${status}`);
  });

  it.each([undefined, null, '', 'degraded'])('treats %s as unknown', (status) => {
    const wrapper = mount(StatusBadge, { props: { status } });
    expect(wrapper.text()).toBe(statusLabels.unknown);
    expect(wrapper.get('span').attributes('data-status')).toBe('unknown');
  });

  it('uses a custom label but keeps the status style', () => {
    const wrapper = mount(StatusBadge, { props: { status: 'ok', label: 'Database: OK' } });
    expect(wrapper.text()).toBe('Database: OK');
    expect(wrapper.get('span').classes()).toContain('rave-status--ok');
  });
});

describe('AppShell', () => {
  it('renders the title in the header and the content in main', () => {
    const wrapper = mount(AppShell, { props: { title: 'Rave Admin' }, slots: { default: '<p>Content</p>' } });
    expect(wrapper.get('header').text()).toContain('Rave Admin');
    expect(wrapper.get('main').html()).toContain('<p>Content</p>');
    expect(wrapper.find('.rave-shell__actions').exists()).toBe(false);
  });

  it('renders header actions and a custom brand', () => {
    const wrapper = mount(AppShell, {
      props: { title: 'Ignored' },
      slots: { brand: '<strong>Logo</strong>', actions: '<button>Sign out</button>' },
    });
    expect(wrapper.get('header strong').text()).toBe('Logo');
    expect(wrapper.text()).not.toContain('Ignored');
    expect(wrapper.get('.rave-shell__actions button').text()).toBe('Sign out');
  });
});

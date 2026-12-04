import { Scope } from "@plectron/reactive";

export const scope = new Scope();
export const owner = (() => {
    const owner = new Scope();
    const value = {scope: true};
    owner.effect(() => value);
    return {owner: owner, value: value};
})();
export const abandon = () => {
    owner.owner = null;
    owner.value = null;
};
export const holder = (() => {
    const raw = {value: 1};
    const proxy = scope.reactive(raw);
    return {raw: raw, proxy: proxy};
})();
export const release = () => {
    holder.raw = null;
    holder.proxy = null;
};
export const effect = (() => {
    const value = {effect: true};
    const stop = scope.effect(() => value);
    return {value: value, stop: stop};
})();
export const stop = () => {
    effect.stop();
    effect.stop = null;
    effect.value = null;
};
export const pending = (() => {
    const value = {pending: true};
    const state = scope.reactive({value: 1});
    const stop = scope.effect(() => { state.value; return value; });
    return {value: value, state: state, stop: stop};
})();
export const cancel = () => {
    pending.state.value = 2;
    pending.stop();
    pending.stop = null;
    pending.value = null;
};
export const computed = (() => {
    const owner = new Scope();
    const value = {computed: true};
    const result = owner.computed(() => value);
    result.value;
    return {owner: owner, value: value, result: result};
})();
export const dispose = () => {
    computed.owner.dispose();
    computed.owner = null;
    computed.value = null;
    computed.result = null;
};
export const boundary = (() => {
    const value = {boundary: true};
    const state = scope.reactive({failed: false});
    scope.boundary(() => {
        scope.effect(() => {
            if (state.failed) { throw new Error("boundary collection"); }
        });
    }, () => value);
    return {value: value, state: state};
})();
export const fail = () => {
    boundary.state.failed = true;
    boundary.value = null;
};

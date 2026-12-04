import { Scope } from "@plectron/reactive";

export const scope = new Scope();
export const state = scope.reactive({value: 1});
export const inside = [];
export const sibling = [];
export const errors = [];
scope.boundary(() => {
    scope.effect(() => {
        const value = state.value;
        inside[inside.length] = value;
        if (value === 2) { throw new Error("protected update"); }
    });
}, (error) => { errors[errors.length] = error.message; });
scope.effect(() => { sibling[sibling.length] = state.value; });
export const update = (value) => { state.value = value; };

export const nested = [];
scope.boundary(() => {
    scope.boundary(() => {
        throw new Error("source setup");
    }, () => { throw new Error("handler setup"); });
}, (error) => { nested[nested.length] = error.message; });
export const source = scope.reactive({value: 1});
scope.boundary(() => {
    scope.boundary(() => {
        scope.effect(() => {
            if (source.value === 2) { throw new Error("nested source update"); }
        });
    }, () => { throw new Error("nested handler update"); });
}, (error) => { nested[nested.length] = error.message; });
export const propagate = () => { source.value = 2; };

export const broken = scope.reactive({value: 1});
scope.boundary(() => {
    scope.effect(() => {
        const value = broken.value;
        if (value === 2) { throw new Error("source update"); }
    });
}, () => { throw new Error("handler update"); });
export const escalate = () => { broken.value = 2; };

export const wrapped = [];
let sync = null;
export const synchronous = scope.boundary((wrap) => {
    sync = wrap((value) => {
        wrapped[wrapped.length] = value;
        return value * 2;
    });
}, () => {});
export const invoke = (value) => sync(value);
export const dispose = () => { synchronous.dispose(); };

export const rejections = [];
let job = null;
scope.boundary((wrap) => {
    job = wrap(async () => {
        await Promise.resolve();
        throw new Error("wrapped async update");
    });
}, (error) => { rejections[rejections.length] = error.message; });
export const schedule = () => job();

let pending = null;
let refuse = null;
export const abandoned = scope.boundary((wrap) => {
    pending = wrap(() => new Promise((resolve, reject) => {
        refuse = reject;
    }));
}, () => {});
export const start = () => pending();
export const retire = () => { abandoned.dispose(); };
export const fail = () => { refuse(new Error("stale async update")); };

export const input = scope.reactive({value: 1, broken: false});
export const observations = [];
export const recoveries = [];
let retry = null;
let setups = 0;
export const recovery = scope.boundary(() => {
    setups += 1;
    scope.effect(() => {
        const value = input.value;
        observations[observations.length] = value;
        if (input.broken) { throw new Error("recoverable update"); }
    });
    return setups;
}, (error, reset) => { retry = reset; }, (failure) => {
    recoveries[recoveries.length] = failure.phase + ":" + failure.primary.message;
});
export const failrecovery = () => { input.broken = true; };
export const resetrecovery = () => {
    input.broken = false;
    return retry();
};

export const fallbackfailures = [];
scope.boundary(() => {
    scope.boundary(() => { throw new Error("fallback primary"); }, () => {
        throw new Error("fallback secondary");
    }, (failure) => {
        fallbackfailures[fallbackfailures.length] = failure.primary.message;
        fallbackfailures[fallbackfailures.length] = failure.secondary.message;
        fallbackfailures[fallbackfailures.length] = failure.phase;
    });
}, () => {});

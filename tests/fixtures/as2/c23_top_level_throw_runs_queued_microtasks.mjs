console.log("before");
Promise.resolve().then(() => console.log("micro-never?"));
throw new RangeError("top-level");

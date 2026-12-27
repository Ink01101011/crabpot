import threading

globals_ = rt._js_node_languages.__globals__
original = globals_["_js_node_default_locale"]
barrier = threading.Barrier(4)

def locale(env):
    barrier.wait(10)
    return "en-US"

globals_["_js_node_default_locale"] = locale
answers, errors = [], []

def call():
    try:
        answers.append(rt._js_node_languages())
    except BaseException as error:
        errors.append(error)

threads = [threading.Thread(target=call) for _ in range(4)]
try:
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join(10)
finally:
    globals_["_js_node_default_locale"] = original
assert all(not thread.is_alive() for thread in threads), "locale builders did not finish"
assert not errors, errors
assert len(answers) == 4
assert all(answer is answers[0] for answer in answers)
assert answers[0] == ["en-US"], answers[0]
assert rt._JS_FROZEN[id(answers[0])] is answers[0]
print("navigator languages: complete, same frozen identity")

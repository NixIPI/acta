/* SPDX-License-Identifier: MIT
 * Copyright (C) 2026 Jaxxen
 */

/* Rendered into a book by `acta theme`; edit acta.kdl or Acta, not this file. */

(function () {
    "use strict";

    var ID_SOURCE = "^(A-[a-z0-9]+-[0-9a-f]{6}|CM-[0-9a-f]{6})$";
    var FOOTER = "Documentation assisted by AI—fact-check from the quotes, the code and the tests. · © Jaxxen & Acta Contributors · MIT";
    var STORAGE_KEY = "acta-provenance-mode";
    var CLASSES = ["stated", "selected", "derived"];

    /* A provenance block is a quotation's blockquote, a selected option's box or
     * a derived statement's line, whose last paragraph starts with an em dash:
     * the attribution. */
    function attributionOf(quote) {
        if (quote.classList.contains("acta-derived")) {
            return quote;
        }
        var paragraphs = quote.querySelectorAll(":scope > p");
        if (paragraphs.length < 1) {
            return null;
        }
        var last = paragraphs[paragraphs.length - 1];
        return last.textContent.trim().charAt(0) === "—" ? last : null;
    }

    function classOf(attribution) {
        var text = attribution.textContent.toLowerCase();
        for (var i = 0; i < CLASSES.length; i++) {
            if (text.indexOf(CLASSES[i]) !== -1) {
                return CLASSES[i];
            }
        }
        return "derived";
    }

    function markProvenance(content) {
        var appendix = document.createElement("section");
        appendix.id = "provenance-appendix";
        appendix.innerHTML = "<h2>Provenance</h2>";
        var list = document.createElement("ol");
        appendix.appendChild(list);
        var n = 0;

        content.querySelectorAll("blockquote, .acta-option, .acta-derived").forEach(function (quote) {
            var attribution = attributionOf(quote);
            if (!attribution) {
                return;
            }
            n += 1;
            quote.classList.add("provenance");
            quote.setAttribute("data-class", classOf(attribution));
            quote.id = "provenance-" + n;

            var ref = document.createElement("sup");
            ref.className = "provenance-ref";
            ref.innerHTML = '<a href="#provenance-item-' + n + '">[' + n + "]</a>";
            quote.parentNode.insertBefore(ref, quote.nextSibling);

            var item = document.createElement("li");
            item.id = "provenance-item-" + n;
            var body = quote.cloneNode(true);
            body.removeAttribute("id");
            var bodyAttribution = attributionOf(body);
            var text = body.innerHTML;
            if (bodyAttribution === body) {
                text = "";
            } else if (bodyAttribution) {
                bodyAttribution.remove();
                text = body.innerHTML;
            }
            item.innerHTML = text +
                '<span class="provenance-attribution">' +
                attribution.innerHTML + "</span>";
            list.appendChild(item);
        });

        if (n > 0) {
            content.appendChild(appendix);
        }
    }

    /* Identifiers are styled wherever they are bold; a definition, bold at the
     * start of its paragraph, also becomes the anchor its identifier links to. */
    function markIdentifiers(content) {
        if (!ID_SOURCE) {
            return;
        }
        var pattern = new RegExp(ID_SOURCE);
        content.querySelectorAll("strong").forEach(function (el) {
            var text = el.textContent.trim();
            if (!pattern.test(text)) {
                return;
            }
            el.classList.add("acta-id");
            var parent = el.parentNode;
            if (parent && parent.tagName === "P" && parent.firstChild === el &&
                !document.getElementById(text)) {
                el.id = text;
            }
        });
    }

    function addFooter(content) {
        if (!FOOTER || content.querySelector(".acta-footer")) {
            return;
        }
        var footer = document.createElement("footer");
        footer.className = "acta-footer";
        footer.textContent = FOOTER;
        content.appendChild(footer);
    }

    function readMode() {
        try {
            return window.localStorage.getItem(STORAGE_KEY) === "refs" ? "refs" : "inline";
        } catch (e) {
            return "inline";
        }
    }

    function writeMode(mode) {
        try {
            window.localStorage.setItem(STORAGE_KEY, mode);
        } catch (e) {
            /* Private windows and blocked storage are not errors. */
        }
    }

    var DESCRIPTION = {
        inline: "Quotes are shown beside the requirements they produced. " +
            "Click to collect them into a per-page appendix.",
        refs: "Quotes are collected into a per-page appendix. " +
            "Click to show them inline."
    };

    function applyMode(mode, control) {
        document.documentElement.setAttribute("data-provenance", mode);
        if (!control) {
            return;
        }
        control.querySelectorAll("[data-mode]").forEach(function (segment) {
            segment.classList.toggle("is-active", segment.getAttribute("data-mode") === mode);
        });
        control.setAttribute("title", DESCRIPTION[mode]);
        control.setAttribute("aria-label", DESCRIPTION[mode]);
    }

    function addToggle() {
        var bar = document.querySelector(".right-buttons") ||
            document.querySelector(".menu-bar");
        if (!bar || document.getElementById("provenance-switch")) {
            return null;
        }
        var control = document.createElement("button");
        control.id = "provenance-switch";
        control.type = "button";

        var label = document.createElement("span");
        label.className = "provenance-switch-label";
        label.textContent = "quotes";
        control.appendChild(label);

        var pill = document.createElement("span");
        pill.className = "provenance-switch-pill";
        control.appendChild(pill);
        ["inline", "refs"].forEach(function (mode) {
            var segment = document.createElement("span");
            segment.setAttribute("data-mode", mode);
            segment.textContent = mode;
            pill.appendChild(segment);
        });

        control.addEventListener("click", function () {
            var next = document.documentElement.getAttribute("data-provenance") === "refs"
                ? "inline" : "refs";
            writeMode(next);
            applyMode(next, control);
        });

        bar.appendChild(control);
        balance(control);
        return control;
    }

    /* mdBook centers the title between the two button groups, so an invisible
     * copy on the left keeps it centered. */
    function balance(control) {
        var left = document.querySelector(".left-buttons");
        if (!left || left.querySelector(".provenance-switch-mirror")) {
            return;
        }
        var mirror = control.cloneNode(true);
        mirror.removeAttribute("id");
        mirror.className = "provenance-switch-mirror";
        mirror.setAttribute("aria-hidden", "true");
        mirror.setAttribute("tabindex", "-1");
        left.appendChild(mirror);
    }

    function init() {
        var content = document.querySelector("main") || document.querySelector(".content");
        if (!content) {
            return;
        }
        markProvenance(content);
        markIdentifiers(content);
        addFooter(content);
        applyMode(readMode(), addToggle());
        /* Anchors are created after load, so the fragment is resolved again. */
        if (window.location.hash) {
            var target = document.getElementById(
                decodeURIComponent(window.location.hash.slice(1)));
            if (target) {
                target.scrollIntoView();
            }
        }
    }

    if (document.readyState === "loading") {
        document.addEventListener("DOMContentLoaded", init);
    } else {
        init();
    }
})();

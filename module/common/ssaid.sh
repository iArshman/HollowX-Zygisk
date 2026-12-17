#!/system/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# HollowX Module Script
#
# Per-app Android ID (SSAID) & Boot-Guard Root Controller
# ABX/XML settings_ssaid.xml handling adapted from DeviceSpoofLab-Magisk (MIT License, yubunus)

BASE_DIR="/data/adb/hollowx"
SSAID_DIR="${BASE_DIR}/ssaid"
STATE_DIR="${BASE_DIR}/state"
BACKUP_DIR="${SSAID_DIR}/backups"
TARGETS_FILE="${SSAID_DIR}/targets.conf"
ENABLED_FILE="${SSAID_DIR}/enabled"
APPLIED_STATE="${SSAID_DIR}/applied.state"
LOG_FILE="${BASE_DIR}/ssaid_bootguard.log"

BOOT_ATTEMPTS_FILE="${STATE_DIR}/boot_attempts"
BOOT_READY_FILE="${STATE_DIR}/boot_guard_ready"
BOOT_GUARD_OFF_FILE="${STATE_DIR}/boot_guard_off"
SAFE_MODE_FILE="${STATE_DIR}/safe_mode"

AI_ABX2XML=""
AI_XML2ABX=""
AI_ERROR=""
AI_APPLIED_COUNT=0
AI_SKIPPED_PKGS=""

ensure_dirs() {
    mkdir -p "$SSAID_DIR" "$STATE_DIR" "$BACKUP_DIR" 2>/dev/null
    chmod 700 "$SSAID_DIR" "$STATE_DIR" "$BACKUP_DIR" 2>/dev/null
}

ssaid_log() {
    ensure_dirs
    printf '[%s] %s\n' "$(date '+%Y-%m-%d %H:%M:%S' 2>/dev/null || echo 'boot')" "$1" >> "$LOG_FILE" 2>/dev/null
    chmod 600 "$LOG_FILE" 2>/dev/null
}

valid_pkg() {
    case "$1" in
        ''|*..*|.*|*.|*[!a-zA-Z0-9._]*) return 1 ;;
        *.*) return 0 ;;
        *) return 1 ;;
    esac
}

valid_hex16() {
    case "$1" in
        [0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f][0-9a-f])
            return 0 ;;
        *)
            return 1 ;;
    esac
}

valid_user() {
    case "$1" in
        ''|*[!0-9]*) return 1 ;;
        *) return 0 ;;
    esac
}

ssaid_path() {
    local U="${1:-0}"
    printf '/data/system/users/%s/settings_ssaid.xml' "$U"
}

list_user_ids() {
    local D U FOUND=0
    for D in /data/system/users/[0-9]*; do
        [ -d "$D" ] || continue
        U="${D##*/}"
        valid_user "$U" || continue
        [ -f "$(ssaid_path "$U")" ] || continue
        printf '%s\n' "$U"
        FOUND=1
    done
    [ "$FOUND" -eq 1 ] || echo "0"
}

is_abx_file() {
    local F="$1" MAGIC
    [ -f "$F" ] || return 1
    MAGIC=$(od -An -tx1 -N4 "$F" 2>/dev/null | tr -d ' \n\r\t')
    [ "$MAGIC" = "41425800" ]
}

resolve_abx_tools() {
    [ -n "$AI_ABX2XML" ] && [ -n "$AI_XML2ABX" ] && return 0
    local CAND
    for CAND in /system/bin/abx2xml /system/xbin/abx2xml /vendor/bin/abx2xml; do
        [ -x "$CAND" ] && { AI_ABX2XML="$CAND"; break; }
    done
    [ -n "$AI_ABX2XML" ] || AI_ABX2XML=$(command -v abx2xml 2>/dev/null)
    for CAND in /system/bin/xml2abx /system/xbin/xml2abx /vendor/bin/xml2abx; do
        [ -x "$CAND" ] && { AI_XML2ABX="$CAND"; break; }
    done
    [ -n "$AI_XML2ABX" ] || AI_XML2ABX=$(command -v xml2abx 2>/dev/null)
    [ -n "$AI_ABX2XML" ] && [ -n "$AI_XML2ABX" ]
}

ssaid_is_enabled() {
    [ -f "$ENABLED_FILE" ] && [ "$(cat "$ENABLED_FILE" 2>/dev/null | tr -d ' \r\n')" = "1" ]
}

backup_once() {
    local AUSER="$1" SRC DEST
    SRC=$(ssaid_path "$AUSER")
    DEST="${BACKUP_DIR}/user${AUSER}_settings_ssaid.xml.orig"
    [ -f "$DEST" ] && return 0
    [ -f "$SRC" ] || return 1
    ensure_dirs
    cp -p "$SRC" "$DEST" 2>/dev/null || return 1
    chmod 600 "$DEST" 2>/dev/null
    ssaid_log "Backed up original SSAID for user ${AUSER}"
    return 0
}

xml_value_for_pkg() {
    local XML="$1" PKG="$2" LINE
    LINE=$(grep -m1 -F "package=\"${PKG}\"" "$XML" 2>/dev/null) || return 1
    [ -n "$LINE" ] || return 1
    printf '%s' "$LINE" | sed -n 's/.*[[:space:]]value="\([^"]*\)".*/\1/p'
}

xml_set_pkg_value() {
    local XML="$1" PKG="$2" VAL="$3" ESC TMP
    TMP="${XML}.s.$$"
    ESC=$(printf '%s' "$PKG" | sed 's/\./\\./g')
    if sed "/package=\"${ESC}\"/ s/\([[:space:]]\)value=\"[^\"]*\"/\1value=\"${VAL}\"/" "$XML" > "$TMP" 2>/dev/null && [ -s "$TMP" ]; then
        mv -f "$TMP" "$XML" 2>/dev/null
        return 0
    fi
    rm -f "$TMP"
    return 1
}

read_current_pkg() {
    local PKG="$1" AUSER="${2:-0}" FILE PLAIN VAL
    valid_pkg "$PKG" || { echo ""; return 1; }
    valid_user "$AUSER" || AUSER="0"
    FILE=$(ssaid_path "$AUSER")
    [ -f "$FILE" ] || { echo ""; return 0; }
    ensure_dirs
    PLAIN="${SSAID_DIR}/.read_${AUSER}.$$.xml"
    if is_abx_file "$FILE"; then
        resolve_abx_tools || { echo ""; return 1; }
        "$AI_ABX2XML" "$FILE" "$PLAIN" 2>/dev/null || { rm -f "$PLAIN"; echo ""; return 1; }
    else
        cp "$FILE" "$PLAIN" 2>/dev/null || { echo ""; return 1; }
    fi
    VAL=$(xml_value_for_pkg "$PLAIN" "$PKG" 2>/dev/null)
    rm -f "$PLAIN"
    printf '%s\n' "$VAL"
}

restore_packages() {
    local AUSER="$1"
    shift
    valid_user "$AUSER" || return 1
    [ "$#" -gt 0 ] || return 0
    local FILE DEST PLAIN BPLAIN ABX_OUT IS_ABX=0 PKG ORIG CHANGED=0
    FILE=$(ssaid_path "$AUSER")
    DEST="${BACKUP_DIR}/user${AUSER}_settings_ssaid.xml.orig"
    [ -f "$DEST" ] || return 0
    [ -f "$FILE" ] || return 0
    ensure_dirs
    PLAIN="${SSAID_DIR}/.rv_${AUSER}.$$.xml"
    BPLAIN="${SSAID_DIR}/.bk_${AUSER}.$$.xml"
    if is_abx_file "$FILE"; then
        IS_ABX=1
        resolve_abx_tools || { AI_ERROR="abx tools unavailable"; return 1; }
        "$AI_ABX2XML" "$FILE" "$PLAIN" 2>/dev/null || { rm -f "$PLAIN"; AI_ERROR="abx2xml failed"; return 1; }
    else
        cp "$FILE" "$PLAIN" 2>/dev/null || return 1
    fi
    if is_abx_file "$DEST"; then
        resolve_abx_tools || { rm -f "$PLAIN"; AI_ERROR="abx tools unavailable"; return 1; }
        "$AI_ABX2XML" "$DEST" "$BPLAIN" 2>/dev/null || { rm -f "$PLAIN" "$BPLAIN"; AI_ERROR="abx2xml backup failed"; return 1; }
    else
        cp "$DEST" "$BPLAIN" 2>/dev/null || { rm -f "$PLAIN"; return 1; }
    fi
    chmod 600 "$PLAIN" "$BPLAIN" 2>/dev/null
    for PKG in "$@"; do
        valid_pkg "$PKG" || continue
        ORIG=$(xml_value_for_pkg "$BPLAIN" "$PKG") || continue
        valid_hex16 "$ORIG" || continue
        if grep -qF "package=\"${PKG}\"" "$PLAIN" 2>/dev/null; then
            xml_set_pkg_value "$PLAIN" "$PKG" "$ORIG"
            CHANGED=1
        fi
    done
    if [ "$CHANGED" -eq 0 ]; then
        rm -f "$PLAIN" "$BPLAIN"
        return 0
    fi
    if [ "$IS_ABX" -eq 1 ]; then
        ABX_OUT="${SSAID_DIR}/.rv_${AUSER}.$$.abx"
        if ! "$AI_XML2ABX" "$PLAIN" "$ABX_OUT" 2>/dev/null || [ ! -s "$ABX_OUT" ]; then
            rm -f "$PLAIN" "$BPLAIN" "$ABX_OUT"
            AI_ERROR="xml2abx failed during restore"
            return 1
        fi
        cat "$ABX_OUT" > "$FILE" 2>/dev/null || { rm -f "$PLAIN" "$BPLAIN" "$ABX_OUT"; return 1; }
        rm -f "$ABX_OUT"
    else
        [ -s "$PLAIN" ] && cat "$PLAIN" > "$FILE" 2>/dev/null || { rm -f "$PLAIN" "$BPLAIN"; return 1; }
    fi
    rm -f "$PLAIN" "$BPLAIN"
    chmod 600 "$FILE" 2>/dev/null
    chown 1000:1000 "$FILE" 2>/dev/null
    restorecon "$FILE" 2>/dev/null || chcon u:object_r:system_data_file:s0 "$FILE" 2>/dev/null
    ssaid_log "Restored original SSAIDs for user ${AUSER}"
    return 0
}

revert_applied() {
    [ -f "$APPLIED_STATE" ] || return 0
    local CUR_USER="0" PKGS="" LINE PKG U
    while IFS= read -r LINE || [ -n "$LINE" ]; do
        case "$LINE" in
            USER=*)
                if [ -n "$PKGS" ]; then
                    restore_packages "$CUR_USER" $PKGS || return 1
                    PKGS=""
                fi
                CUR_USER="${LINE#USER=}"
                ;;
            PKG=*)
                PKG="${LINE#PKG=}"
                valid_pkg "$PKG" && PKGS="${PKGS} ${PKG}"
                ;;
            ENTRY=*)
                U="${LINE#ENTRY=}"
                PKG="${U#*:}"
                U="${U%%:*}"
                if valid_user "$U" && valid_pkg "$PKG"; then
                    restore_packages "$U" "$PKG" || return 1
                fi
                ;;
        esac
    done < "$APPLIED_STATE"
    if [ -n "$PKGS" ]; then
        restore_packages "$CUR_USER" $PKGS || return 1
    fi
    rm -f "$APPLIED_STATE" 2>/dev/null
    return 0
}

apply_targets() {
    local AUSER="${1:-0}" FILE PLAIN ABX_OUT IS_ABX=0 LINE PKG VAL APPLIED_LIST=""
    AI_APPLIED_COUNT=0
    AI_SKIPPED_PKGS=""
    [ -f "$TARGETS_FILE" ] || return 0
    [ -s "$TARGETS_FILE" ] || return 0
    FILE=$(ssaid_path "$AUSER")
    [ -f "$FILE" ] || { AI_ERROR="SSAID file missing: $FILE"; return 1; }
    backup_once "$AUSER" || { AI_ERROR="Backup failed"; return 1; }
    ensure_dirs
    PLAIN="${SSAID_DIR}/.apply_${AUSER}.$$.xml"
    if is_abx_file "$FILE"; then
        IS_ABX=1
        resolve_abx_tools || { AI_ERROR="abx2xml/xml2abx unavailable"; return 1; }
        "$AI_ABX2XML" "$FILE" "$PLAIN" 2>/dev/null || { rm -f "$PLAIN"; AI_ERROR="abx2xml failed"; return 1; }
    else
        cp "$FILE" "$PLAIN" 2>/dev/null || { AI_ERROR="Cannot read SSAID"; return 1; }
    fi
    chmod 600 "$PLAIN" 2>/dev/null

    while IFS='=' read -r PKG VAL || [ -n "$PKG" ]; do
        case "$PKG" in ''|'#'*) continue ;; esac
        VAL=$(printf '%s' "$VAL" | tr 'A-F' 'a-f' | tr -d ' \r\n')
        valid_pkg "$PKG" || continue
        valid_hex16 "$VAL" || continue
        if grep -qF "package=\"${PKG}\"" "$PLAIN" 2>/dev/null; then
            if xml_set_pkg_value "$PLAIN" "$PKG" "$VAL"; then
                AI_APPLIED_COUNT=$((AI_APPLIED_COUNT + 1))
                APPLIED_LIST="${APPLIED_LIST} ${PKG}"
            fi
        else
            AI_SKIPPED_PKGS="${AI_SKIPPED_PKGS}${AI_SKIPPED_PKGS:+, }${PKG}"
        fi
    done < "$TARGETS_FILE"

    if [ "$AI_APPLIED_COUNT" -eq 0 ]; then
        rm -f "$PLAIN"
        ssaid_log "No matching packages found in settings_ssaid.xml for user ${AUSER} (skipped: ${AI_SKIPPED_PKGS:-none})"
        return 0
    fi

    if [ "$IS_ABX" -eq 1 ]; then
        ABX_OUT="${SSAID_DIR}/.apply_${AUSER}.$$.abx"
        if ! "$AI_XML2ABX" "$PLAIN" "$ABX_OUT" 2>/dev/null || [ ! -s "$ABX_OUT" ]; then
            rm -f "$PLAIN" "$ABX_OUT"
            AI_ERROR="xml2abx failed"
            return 1
        fi
        cat "$ABX_OUT" > "$FILE" 2>/dev/null || { rm -f "$PLAIN" "$ABX_OUT"; AI_ERROR="Write failed"; return 1; }
        rm -f "$ABX_OUT"
    else
        [ -s "$PLAIN" ] && cat "$PLAIN" > "$FILE" 2>/dev/null || { rm -f "$PLAIN"; AI_ERROR="Write failed"; return 1; }
    fi
    rm -f "$PLAIN"
    chmod 600 "$FILE" 2>/dev/null
    chown 1000:1000 "$FILE" 2>/dev/null
    restorecon "$FILE" 2>/dev/null || chcon u:object_r:system_data_file:s0 "$FILE" 2>/dev/null

    {
        echo "USER=${AUSER}"
        for PKG in $APPLIED_LIST; do
            echo "PKG=${PKG}"
        done
    } >> "$APPLIED_STATE" 2>/dev/null
    chmod 600 "$APPLIED_STATE" 2>/dev/null
    ssaid_log "Applied custom SSAID to ${AI_APPLIED_COUNT} package(s) for user ${AUSER}${AI_SKIPPED_PKGS:+; pending first launch: ${AI_SKIPPED_PKGS}}"
    return 0
}

cmd_set() {
    local PKG="$1" VAL TMP
    VAL=$(printf '%s' "$2" | tr 'A-F' 'a-f' | tr -d ' \r\n')
    valid_pkg "$PKG" || { echo "Invalid package name" >&2; return 1; }
    valid_hex16 "$VAL" || { echo "SSAID must be 16 lowercase hex chars" >&2; return 1; }
    ensure_dirs
    TMP="${TARGETS_FILE}.tmp.$$"
    if [ -f "$TARGETS_FILE" ]; then
        grep -v "^${PKG}=" "$TARGETS_FILE" > "$TMP" 2>/dev/null || true
    else
        : > "$TMP"
    fi
    printf '%s=%s\n' "$PKG" "$VAL" >> "$TMP"
    mv -f "$TMP" "$TARGETS_FILE"
    chmod 600 "$TARGETS_FILE" 2>/dev/null
    echo "ok"
}

cmd_remove() {
    local PKG="$1" TMP
    valid_pkg "$PKG" || { echo "Invalid package name" >&2; return 1; }
    ensure_dirs
    if [ -f "$TARGETS_FILE" ]; then
        TMP="${TARGETS_FILE}.tmp.$$"
        grep -v "^${PKG}=" "$TARGETS_FILE" > "$TMP" 2>/dev/null || true
        mv -f "$TMP" "$TARGETS_FILE"
        chmod 600 "$TARGETS_FILE" 2>/dev/null
    fi
    echo "ok"
}

cmd_status_json() {
    ensure_dirs
    local EN="false" SM="false" BG="true" BR="false" ABX="false" ATT=0 TCNT=0 ACNT=0
    local FIRST=1 LINE PKG VAL JSON_TGTS="["
    ssaid_is_enabled && EN="true"
    [ -f "$SAFE_MODE_FILE" ] && SM="true"
    [ -f "$BOOT_GUARD_OFF_FILE" ] && BG="false"
    [ -f "$BOOT_READY_FILE" ] && BR="true"
    resolve_abx_tools && ABX="true"
    if [ -f "$BOOT_ATTEMPTS_FILE" ]; then
        ATT=$(cat "$BOOT_ATTEMPTS_FILE" 2>/dev/null | tr -dc '0-9')
        [ -n "$ATT" ] || ATT=0
    fi
    if [ -f "$APPLIED_STATE" ]; then
        ACNT=$(grep -c '^PKG=' "$APPLIED_STATE" 2>/dev/null || echo 0)
    fi
    if [ -f "$TARGETS_FILE" ]; then
        while IFS='=' read -r PKG VAL || [ -n "$PKG" ]; do
            case "$PKG" in ''|'#'*) continue ;; esac
            VAL=$(printf '%s' "$VAL" | tr 'A-F' 'a-f' | tr -d ' \r\n')
            valid_pkg "$PKG" && valid_hex16 "$VAL" || continue
            TCNT=$((TCNT + 1))
            [ "$FIRST" -eq 1 ] || JSON_TGTS="${JSON_TGTS},"
            FIRST=0
            JSON_TGTS="${JSON_TGTS}{\"package\":\"${PKG}\",\"ssaid\":\"${VAL}\"}"
        done < "$TARGETS_FILE"
    fi
    JSON_TGTS="${JSON_TGTS}]"
    printf '{"enabled":%s,"safeMode":%s,"bootGuardEnabled":%s,"bootGuardReady":%s,"bootAttempts":%s,"abxSupported":%s,"targetCount":%s,"appliedCount":%s,"targets":%s}\n' \
        "$EN" "$SM" "$BG" "$BR" "$ATT" "$ABX" "$TCNT" "$ACNT" "$JSON_TGTS"
}

case "$1" in
    status)
        cmd_status_json
        ;;
    set)
        cmd_set "$2" "$3"
        ;;
    remove)
        cmd_remove "$2"
        ;;
    toggle)
        ensure_dirs
        if [ "$2" = "1" ] || [ "$2" = "true" ]; then
            echo "1" > "$ENABLED_FILE"
        else
            echo "0" > "$ENABLED_FILE"
        fi
        chmod 600 "$ENABLED_FILE" 2>/dev/null
        echo "ok"
        ;;
    toggle-boot-guard)
        ensure_dirs
        if [ "$2" = "0" ] || [ "$2" = "false" ]; then
            touch "$BOOT_GUARD_OFF_FILE"
        else
            rm -f "$BOOT_GUARD_OFF_FILE"
        fi
        echo "ok"
        ;;
    clear-safe-mode)
        rm -f "$SAFE_MODE_FILE" "$BOOT_ATTEMPTS_FILE" 2>/dev/null
        ssaid_log "Safe mode cleared manually by user"
        echo "ok"
        ;;
    read-current)
        read_current_pkg "$2" "${3:-0}"
        ;;
    restore-all|boot-revert)
        revert_applied
        ;;
    boot-reconcile)
        revert_applied || exit 1
        if [ -f "$SAFE_MODE_FILE" ]; then
            ssaid_log "Safe mode active - skipping SSAID apply"
            exit 0
        fi
        if ssaid_is_enabled; then
            : > "$APPLIED_STATE" 2>/dev/null
            for U in $(list_user_ids); do
                apply_targets "$U"
            done
        fi
        ;;
    *)
        echo "Usage: $0 {status|set|remove|toggle|toggle-boot-guard|clear-safe-mode|read-current|restore-all|boot-reconcile|boot-revert}" >&2
        exit 1
        ;;
esac

#!/sbin/openrc-run

# shellcheck disable=SC2034,SC2154

name=${RC_SVCNAME}
description='Uniswap Daemon - Reallocate Liqudity Providers'

supervisor=supervise-daemon
command=/usr/local/sbin/${name}
command_args="-c /etc/${name}.conf -d /var/spool/${name} -l /var/log/${name}"
command_user=${name}:${name}
pidfile=/var/run/${name}.pid

depend()
{
	need net
}

start_pre()
{
	checkpath -dm 750 -o "${command_user}" \
		"/var/spool/${name}" "/var/log/${name}"
}

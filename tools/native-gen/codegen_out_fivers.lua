-- Output format for the Cfx.re native codegen (ext/natives/codegen.lua).
--
-- native-gen runs, in ext/natives,
--   lua53 codegen.lua inp/natives_global.lua fivers server
-- with a dofile hook that loads this file in place of
-- codegen_out_fivers.lua, so the sources are left as they are. It prints one
-- JSON document with every native of the API set, in the same selection the
-- official Lua, JS and C# outputs use (matchApiSet).

local json = require('dkjson')

local function typeInfo(t)
	if not t then
		return nil
	end

	return {
		name = t.name,
		nativeType = t.nativeType,
		subType = t.subType,
	}
end

local list = {}

for _, v in ipairs(_natives) do
	if matchApiSet(v) then
		local args = {}

		for _, a in ipairs(v.arguments or {}) do
			local t = typeInfo(a.type)
			t.pointer = a.pointer and true or false
			t.argName = a.name
			table.insert(args, t)
		end

		local doc = parseDocString(v)
		local params = {}

		if doc then
			for _, p in ipairs(doc.params) do
				table.insert(params, { name = p[1], text = trim(p[2]) })
			end
		end

		table.insert(list, {
			name = v.name,
			hash = v.hash,
			ns = v.ns or '',
			apiset = v.apiset,
			aliases = v.aliases,
			arguments = args,
			returns = typeInfo(v.returns),
			summary = doc and doc.summary or '',
			params = params,
			returnsDoc = doc and trim(doc.returns) or '',
		})
	end
end

print(json.encode({ apiset = gApiSet, natives = list }, { indent = false }))

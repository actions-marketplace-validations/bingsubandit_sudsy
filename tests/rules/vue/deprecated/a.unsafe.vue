<template>
  <C :title.sync="t" @click="go" @keyup.13="k" inline-template v-is="c" />
  <p slot="head" is="row"></p><slot name="x" />
  <template scope="p" slot-scope="q"></template>
  <tr is="vue:row" v-model:title="t" @keyup.enter="k"></tr>
</template>
